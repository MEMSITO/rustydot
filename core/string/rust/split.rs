//**************************************************************************
//  split.rs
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

use super::search::{find, widen_key};
use super::{input, StringRange};
use std::ffi::{c_char, c_void};
use std::ops::Range;

type Emit = extern "C" fn(*mut c_void, i32, i32);

// Return the next field, and leave the unsplit suffix (or prefix) for the
// caller. An empty separator splits at UTF-32 code unit boundaries.
fn next_field<T: Copy>(
    text: &[u32],
    key: &[T],
    remaining: &mut Range<usize>,
    reverse: bool,
    convert: &impl Fn(T) -> u32,
) -> Option<Range<usize>> {
    let rest = &text[remaining.clone()];
    let boundary = if key.is_empty() {
        if rest.len() <= 1 {
            return None;
        }
        if reverse {
            rest.len() - 1
        } else {
            1
        }
    } else {
        find(
            rest,
            key,
            if reverse { -1 } else { 0 },
            reverse,
            convert,
            false,
        )?
    };
    let pos = remaining.start + boundary;
    if reverse {
        let field = pos + key.len()..remaining.end;
        remaining.end = pos;
        Some(field)
    } else {
        let field = remaining.start..pos;
        remaining.start = pos + key.len();
        Some(field)
    }
}

fn split<T: Copy>(
    text: &[u32],
    key: &[T],
    convert: impl Fn(T) -> u32,
    allow_empty: bool,
    limit: i32,
    reverse: bool,
    mut emit: impl FnMut(Range<usize>),
) {
    let mut remaining = 0..text.len();
    let mut emitted = 0;
    loop {
        let rest = remaining.clone();
        if reverse && limit > 0 && emitted == limit {
            if allow_empty || !rest.is_empty() {
                emit(rest);
            }
            break;
        }
        let Some(field) = next_field(text, key, &mut remaining, reverse, &convert) else {
            // rsplit("", false) historically yields one empty field on empty input.
            if allow_empty || !rest.is_empty() || (reverse && key.is_empty()) {
                emit(rest);
            }
            break;
        };
        if allow_empty || !field.is_empty() {
            if limit > 0 && emitted == limit {
                emit(rest);
                break;
            }
            emit(field);
            emitted += 1;
        }
    }
}

fn emitter(emit: Emit, context: *mut c_void) -> impl FnMut(Range<usize>) {
    move |r| emit(context, r.start as i32, r.len() as i32)
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_split(
    src: *const u32,
    len: usize,
    key: *const u32,
    n: usize,
    allow_empty: bool,
    limit: i32,
    reverse: bool,
    emit: Emit,
    context: *mut c_void,
) {
    split(
        input(src, len),
        input(key, n),
        |c| c,
        allow_empty,
        limit,
        reverse,
        emitter(emit, context),
    );
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_split_bytes(
    src: *const u32,
    len: usize,
    key: *const c_char,
    n: usize,
    allow_empty: bool,
    limit: i32,
    reverse: bool,
    emit: Emit,
    context: *mut c_void,
) {
    split(
        input(src, len),
        input(key, n),
        |c| widen_key(c, n, false),
        allow_empty,
        limit,
        reverse,
        emitter(emit, context),
    );
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_split_spaces(
    src: *const u32,
    len: usize,
    limit: i32,
    emit: Emit,
    context: *mut c_void,
) {
    let text = input(src, len);
    let mut cursor = 0;
    let mut emitted = 0;
    while let Some(skip) = text[cursor..].iter().position(|&c| c > 32) {
        let start = cursor + skip;
        cursor = if limit > 0 && emitted == limit {
            len
        } else {
            text[start..]
                .iter()
                .position(|&c| c <= 32)
                .map_or(len, |n| start + n)
        };
        emit(context, start as i32, (cursor - start) as i32);
        emitted += 1;
    }
}

fn slice<T: Copy>(text: &[u32], key: &[T], index: i32, convert: impl Fn(T) -> u32) -> StringRange {
    let mut remaining = 0..text.len();
    let mut selected = 0..0;
    if !key.is_empty() && index >= 0 {
        for i in 0..=index {
            match next_field(text, key, &mut remaining, false, &convert) {
                Some(field) if i == index => selected = field,
                Some(_) => continue,
                None if i == 0 || i == index => selected = remaining,
                None => (),
            }
            break;
        }
    }
    StringRange {
        start: selected.start as i32,
        len: selected.len() as i32,
    }
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_slice(
    src: *const u32,
    len: usize,
    key: *const u32,
    n: usize,
    index: i32,
    part: &mut StringRange,
) {
    *part = slice(input(src, len), input(key, n), index, |c| c);
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_slice_bytes(
    src: *const u32,
    len: usize,
    key: *const c_char,
    n: usize,
    index: i32,
    part: &mut StringRange,
) {
    *part = slice(input(src, len), input(key, n), index, |c| {
        widen_key(c, n, false)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_limit_counts_emitted_fields() {
        let text: Vec<u32> = ",a,,b,c,".chars().map(u32::from).collect();
        let mut fields = Vec::new();
        let comma = [u32::from(',')];
        split(&text, &comma, |c| c, false, 1, false, |r| fields.push(r));
        assert_eq!(fields, [1..2, 4..8]);
        fields.clear();
        split(&text, &comma, |c| c, false, 1, true, |r| fields.push(r));
        assert_eq!(fields, [6..7, 0..5]);
    }
}
