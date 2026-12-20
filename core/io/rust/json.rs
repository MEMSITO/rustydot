//**************************************************************************
//  json.rs
//**************************************************************************
//                         This file is part of:
//                             RUSTYDOT ENGINE
//                        https://godotengine.org
//**************************************************************************
// Copyright (c) 2026-present Rustydot Engine contributors
//                                          (see RUSTYDOT_AUTHORS.md)
// Copyright (c) 2014-present Godot Engine contributors (see AUTHORS.md).
// Copyright (c) 2007-2014 Juan Linietsky, Ariel Manzur.
//
// Permission is hereby granted, free of charge, to any person obtaining
// a copy of this software and associated documentation files (the
// "Software"), to deal in the Software without restriction, including
// without limitation the rights to use, copy, modify, merge, publish,
// distribute, sublicense, and/or sell copies of the Software, and to
// permit persons to whom the Software is furnished to do so, subject to
// the following conditions:
//
// The above copyright notice and this permission notice shall be
// included in all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
// EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
// MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
// IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
// CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
// TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
// SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
//**************************************************************************

use super::input;
use std::ffi::c_void;

#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Event {
    Null,
    Bool,
    Number,
    String,
    Key,
    Array,
    Object,
    End,
    Error,
    ExponentClamped,
}

type Emit = extern "C" fn(*mut c_void, Event, *const u32, usize, f64);
type Result<T> = std::result::Result<T, String>;

const DEPTH_ERROR: &str = "JSON structure is too deep";
const TRAILING: &str = "Expected 'EOF'";
const UNTERMINATED: &str = "Unterminated string";
const LEAD: &str = "Invalid UTF-16 sequence in string, unpaired lead surrogate";

#[derive(Clone, Copy, PartialEq)]
enum State {
    ArrayValue,
    ArrayComma,
    Key,
    Colon,
    ObjectValue,
    ObjectComma,
}

struct Parser<'a, F> {
    text: &'a [u32],
    pos: usize,
    line: i32,
    emit: F,
    string: Vec<u32>,
}

impl<F: FnMut(Event, &[u32], f64)> Parser<'_, F> {
    fn peek(&self) -> u32 {
        self.text.get(self.pos).copied().unwrap_or(0)
    }

    fn take(&mut self) -> Result<u32> {
        let c = self.peek();
        if c == 0 {
            return Err(UNTERMINATED.into());
        }
        self.pos += 1;
        Ok(c)
    }

    fn hex(&mut self) -> Result<u32> {
        let mut value = 0;
        for _ in 0..4 {
            let c = self.take()?;
            let digit = char::from_u32(c)
                .and_then(|ch| ch.to_digit(16))
                .ok_or("Malformed hex constant in string")?;
            value = (value << 4) | digit;
        }
        Ok(value)
    }

    fn escape(&mut self) -> Result<u32> {
        let c = self.take()?;
        Ok(match char::from_u32(c) {
            Some('b') => 8,
            Some('t') => 9,
            Some('n') => 10,
            Some('f') => 12,
            Some('r') => 13,
            Some('"' | '\\' | '/') => c,
            Some('u') => {
                let first = self.hex()?;
                match first {
                    0xd800..=0xdbff => {
                        if self.text.get(self.pos..self.pos + 2) != Some(&[92, 117][..]) {
                            return Err(LEAD.into());
                        }
                        self.pos += 2;
                        let second = self.hex()?;
                        if !(0xdc00..=0xdfff).contains(&second) {
                            return Err(LEAD.into());
                        }
                        0x10000 + ((first - 0xd800) << 10) + (second - 0xdc00)
                    }
                    0xdc00..=0xdfff => {
                        return Err(
                            "Invalid UTF-16 sequence in string, unpaired trail surrogate".into(),
                        )
                    }
                    _ => first,
                }
            }
            _ => return Err("Invalid escape sequence".into()),
        })
    }

    fn quoted(&mut self) -> Result<()> {
        self.pos += 1;
        self.string.clear();
        loop {
            let c = match self.take()? {
                34 => return Ok(()),
                92 => self.escape()?,
                10 => {
                    self.line += 1;
                    10
                }
                c => c,
            };
            self.string.push(c);
        }
    }

    fn skip_space(&mut self) {
        while matches!(self.peek(), 1..=32) {
            self.line += i32::from(self.peek() == 10);
            self.pos += 1;
        }
    }

    fn identifier(&mut self) -> Result<()> {
        let start = self.pos;
        while matches!(self.peek(),65..=90|97..=122) {
            self.pos += 1;
        }
        let word = &self.text[start..self.pos];
        let matches = |s: &[u8]| word.iter().copied().eq(s.iter().copied().map(u32::from));
        if matches(b"true") {
            (self.emit)(Event::Bool, &[], 1.);
        } else if matches(b"false") {
            (self.emit)(Event::Bool, &[], 0.);
        } else if matches(b"null") {
            (self.emit)(Event::Null, &[], 0.);
        } else {
            let id: String = word.iter().map(|&c| char::from(c as u8)).collect();
            return Err(format!("Expected 'true', 'false', or 'null', got '{id}'"));
        }
        Ok(())
    }

    fn number(&mut self) -> Result<()> {
        let mut consumed = 0;
        let mut clamped = false;
        // parse() checks the trailing NUL required by the engine's decimal reader.
        let value = unsafe {
            crate::string::parse_float(self.text[self.pos..].as_ptr(), &mut consumed, &mut clamped)
        };
        if consumed == 0 {
            return Err(TRAILING.into());
        }
        self.pos += consumed;
        if clamped {
            (self.emit)(Event::ExponentClamped, &[], 0.);
        }
        (self.emit)(Event::Number, &[], value);
        Ok(())
    }

    // An explicit stack also bounds native stack use on small worker threads.
    fn parse(&mut self, limit: usize) -> Result<()> {
        if self.text.len() <= 1 || self.text.last() != Some(&0) {
            return Err("Unknown error getting token".into());
        }
        let mut stack = Vec::new();
        loop {
            let state = stack.last().copied();
            if self.pos == self.text.len() - 1 && state.is_some() {
                return Err(match state {
                    Some(State::ArrayValue | State::ArrayComma) => "Expected ']'",
                    Some(State::Colon) => "Expected ':'",
                    _ => "Expected '}'",
                }
                .into());
            }
            self.skip_space();
            let ch = char::from_u32(self.peek()).unwrap_or(char::REPLACEMENT_CHARACTER);
            if ch == '"' {
                self.quoted()?;
            } else if !matches!(ch,'{'|'}'|'['|']'|':'|','|'-'|'0'..='9'|'a'..='z'|'A'..='Z'|'\0') {
                return Err("Unexpected character".into());
            }

            match state {
                Some(State::ArrayValue | State::ArrayComma) if ch == ']' => {}
                Some(State::Key | State::ObjectComma) if ch == '}' => {}
                Some(State::ArrayComma | State::ObjectComma) => {
                    let array = state == Some(State::ArrayComma);
                    if ch != ',' {
                        return Err(if array {
                            "Expected ','"
                        } else {
                            "Expected '}' or ','"
                        }
                        .into());
                    }
                    stack.pop();
                    stack.push(if array { State::ArrayValue } else { State::Key });
                    self.pos += 1;
                    continue;
                }
                Some(State::Key) => {
                    if ch != '"' {
                        return Err("Expected key".into());
                    }
                    (self.emit)(Event::Key, &self.string, 0.);
                    stack.pop();
                    stack.push(State::Colon);
                    continue;
                }
                Some(State::Colon) => {
                    if ch != ':' {
                        return Err("Expected ':'".into());
                    }
                    self.pos += 1;
                    stack.pop();
                    stack.push(State::ObjectValue);
                    continue;
                }
                _ => {
                    if stack.len() > limit {
                        return Err(DEPTH_ERROR.into());
                    }
                    if let Some(parent) = stack.last_mut() {
                        *parent = if *parent == State::ArrayValue {
                            State::ArrayComma
                        } else {
                            State::ObjectComma
                        };
                    }
                    match ch {
                        '{' | '[' => {
                            self.pos += 1;
                            let array = ch == '[';
                            stack.push(if array { State::ArrayValue } else { State::Key });
                            (self.emit)(if array { Event::Array } else { Event::Object }, &[], 0.);
                            continue;
                        }
                        '"' => (self.emit)(Event::String, &self.string, 0.),
                        '0'..='9' | '-' => self.number()?,
                        'a'..='z' | 'A'..='Z' => self.identifier()?,
                        '\0' => return Err("Expected value, got 'EOF'".into()),
                        _ => return Err(format!("Expected value, got ''{ch}''")),
                    }
                    if stack.is_empty() {
                        break;
                    }
                    continue;
                }
            }
            self.pos += 1;
            stack.pop();
            (self.emit)(Event::End, &[], 0.);
            if stack.is_empty() {
                break;
            }
        }
        self.skip_space();
        if self.peek() != 0 {
            return Err(TRAILING.into());
        }
        Ok(())
    }
}

#[no_mangle]
unsafe extern "C" fn rd_io_json_parse(
    text: *const u32,
    len: usize,
    limit: usize,
    emit: Emit,
    ctx: *mut c_void,
    line: *mut i32,
) -> i32 {
    // Nonempty Godot Strings have a trailing zero outside their reported length.
    let text = unsafe { input(text, if len == 0 { 0 } else { len + 1 }) };
    let mut parser = Parser {
        text,
        pos: 0,
        line: 0,
        string: Vec::new(),
        emit: |kind, data: &[u32], value| emit(ctx, kind, data.as_ptr(), data.len(), value),
    };
    let result = parser.parse(limit);
    unsafe { line.write(parser.line) };
    if let Err(message) = result {
        let chars = message.chars().map(u32::from).collect::<Vec<_>>();
        emit(ctx, Event::Error, chars.as_ptr(), chars.len(), 0.);
        if message == DEPTH_ERROR {
            return 2;
        }
        if message == TRAILING {
            return 3;
        }
        return 1;
    }
    0
}

#[test]
fn structured_values() {
    let check = |s: &str| {
        let text = s.chars().map(u32::from).chain([0]).collect::<Vec<_>>();
        let mut events = Vec::new();
        let mut parser = Parser {
            text: &text,
            pos: 0,
            line: 0,
            string: Vec::new(),
            emit: |k, t: &[u32], n| events.push((k, t.to_vec(), n)),
        };
        parser.parse(3).map(|_| events)
    };
    let values = check(r#"{"a":[true,null,-2.5e1,"\ud83d\ude00",]}"#).unwrap();
    assert_eq!(values[1].0, Event::Key);
    assert_eq!(values[5].2, -25.);
    assert_eq!(values[6].1, [0x1f600]);
    assert_eq!(values[8].0, Event::End);
    for bad in [
        r#""\uD800""#,
        r#""\uDC00""#,
        r#""\u0""#,
        "[1 2]",
        "[",
        "{1:2}",
        "null x",
        "-",
        "[\n,]",
    ] {
        assert!(check(bad).is_err(), "{bad}");
    }
    assert_eq!(check("[[[[0]]]]").unwrap_err(), DEPTH_ERROR);
}

pub(crate) fn parse_events(
    text: &str,
    limit: usize,
    emit: impl FnMut(Event, &[u32], f64),
) -> Result<()> {
    let text = text.chars().map(u32::from).chain([0]).collect::<Vec<_>>();
    Parser {
        text: &text,
        pos: 0,
        line: 0,
        string: Vec::new(),
        emit,
    }
    .parse(limit)
}
