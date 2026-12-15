//**************************************************************************
//  xml.rs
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
use std::ops::Range;

// Values match XMLParser::NodeType.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    None,
    Element,
    End,
    Text,
    Comment,
    Cdata,
    Unknown,
}

#[repr(C)]
struct Node {
    consumed: usize,
    lines: usize,
    start: usize,
    len: usize,
    kind: Kind,
    empty: bool,
}

struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
    lines: usize,
}

fn space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r')
}

impl<'a> Cursor<'a> {
    fn peek(&self) -> u8 {
        self.data.get(self.pos).copied().unwrap_or(0)
    }

    fn step(&mut self) {
        if self.pos < self.data.len() {
            self.lines += usize::from(self.peek() == b'\n');
            self.pos += 1;
        }
    }

    fn take_until(&mut self, stop: impl Fn(u8) -> bool) -> Range<usize> {
        let start = self.pos;
        while self.peek() != 0 && !stop(self.peek()) {
            self.step();
        }
        start..self.pos
    }

    fn node(&self, kind: Kind, name: Range<usize>, empty: bool) -> Node {
        Node {
            consumed: self.pos,
            lines: self.lines,
            start: name.start,
            len: name.len(),
            kind,
            empty,
        }
    }

    fn declaration(&mut self) -> Node {
        self.step(); // !
        let rest = &self.data[self.pos..];
        if rest.starts_with(b"--") {
            // irrXML compatibility: comments skip to --> without advancing the line counter.
            self.pos += 2;
            let start = self.pos;
            let end = self.data[start..]
                .windows(3)
                .position(|w| w == b"-->")
                .map_or(self.data.len(), |n| start + n);
            self.pos = (end + 3).min(self.data.len());
            return self.node(Kind::Comment, start..end, false);
        }
        if self.peek() == b'[' {
            for _ in 0..7 {
                if self.peek() != 0 {
                    self.step();
                }
            }
            let start = self.pos;
            while self.peek() != 0 && !self.data[self.pos..].starts_with(b"]]>") {
                self.step();
            }
            let end = self.pos;
            if self.peek() != 0 {
                self.pos += 3;
            }
            return self.node(Kind::Cdata, start..end, false);
        }
        // DOCTYPE may contain nested declarations.
        let start = self.pos;
        let mut depth = 1usize;
        while self.peek() != 0 {
            match self.peek() {
                b'<' => depth += 1,
                b'>' => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                _ => (),
            }
            self.step();
        }
        let end = self.pos;
        if self.peek() != 0 {
            self.step();
        }
        self.node(Kind::Comment, start..end, false)
    }

    fn next(mut self, mut attribute: impl FnMut(&[u8], &[u8])) -> Node {
        let text = self.take_until(|c| c == b'<');
        if text.len() >= 3 || self.data[text.clone()].iter().any(|&c| !space(c)) {
            return self.node(Kind::Text, text, false);
        }
        if self.peek() == 0 {
            return self.node(Kind::None, 0..0, false);
        }
        self.step();
        match self.peek() {
            b'!' => return self.declaration(),
            b'/' | b'?' => {
                let kind = if self.peek() == b'/' {
                    self.step();
                    Kind::End
                } else {
                    Kind::Unknown
                };
                let name = self.take_until(|c| c == b'>');
                if self.peek() != 0 {
                    self.step();
                }
                return self.node(kind, name, false);
            }
            _ => (),
        }
        let mut name = self.take_until(|c| space(c) || c == b'>');
        let mut empty = self.data[name.clone()].ends_with(b"/");
        if empty {
            name.end -= 1;
        }
        while self.peek() != 0 && self.peek() != b'>' {
            if space(self.peek()) {
                self.step();
                continue;
            }
            if self.peek() == b'/' {
                self.step();
                empty = true;
                break;
            }
            let key = self.take_until(|c| space(c) || c == b'=');
            if self.peek() == 0 {
                break;
            }
            self.step();
            self.take_until(|c| matches!(c, b'"' | b'\''));
            let quote = self.peek();
            if quote == 0 {
                break;
            }
            self.step();
            let value = self.take_until(|c| c == quote);
            if self.peek() != 0 {
                self.step();
            }
            attribute(&self.data[key], &self.data[value]);
        }
        if self.peek() != 0 {
            self.step();
        }
        self.node(Kind::Element, name, empty)
    }
}

type Attribute = extern "C" fn(*mut c_void, *const u8, usize, *const u8, usize);

#[no_mangle]
unsafe extern "C" fn rd_io_xml_next(
    data: *const u8,
    len: usize,
    emit: Attribute,
    ctx: *mut c_void,
    out: *mut Node,
) {
    let cursor = Cursor {
        data: unsafe { input(data, len) },
        pos: 0,
        lines: 0,
    };
    let node =
        cursor.next(|key, value| emit(ctx, key.as_ptr(), key.len(), value.as_ptr(), value.len()));
    unsafe { out.write(node) };
}

#[test]
fn truncated_xml() {
    for data in [
        b"<a b='c' />".as_slice(),
        b"<![CDATA[<\n>]]>",
        b"<!-- < -->",
        b"<!DOCTYPE a [<!ELEMENT a ANY>]>",
    ] {
        for n in 1..=data.len() {
            let node = Cursor {
                data: &data[..n],
                pos: 0,
                lines: 0,
            }
            .next(|_, _| {});
            assert!(node.consumed > 0 && node.consumed <= n);
            assert!(node.start + node.len <= n);
        }
    }
    let node = Cursor {
        data: b"\n<tag a='x'/>",
        pos: 0,
        lines: 0,
    }
    .next(|k, v| assert_eq!((k, v), (&b"a"[..], &b"x"[..])));
    assert!(node.empty);
    assert_eq!(node.lines, 1);
    assert_eq!(node.kind, Kind::Element);
}
