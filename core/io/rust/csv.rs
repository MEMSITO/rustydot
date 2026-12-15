//**************************************************************************
//  csv.rs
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

use super::{input, Field};
use std::ffi::c_void;

const QUOTE: u32 = b'"' as u32;
const LF: u32 = b'\n' as u32;

fn parse(line: &[u32], delimiter: u32, mut emit: impl FnMut(&[u32])) -> bool {
    let mut field = Vec::new();
    let mut quoted = false;
    let mut iter = line.iter().copied().peekable();
    while let Some(c) = iter.next() {
        if c == delimiter && !quoted {
            emit(&field);
            field.clear();
        } else if c == QUOTE {
            if quoted && iter.next_if_eq(&QUOTE).is_some() {
                field.push(QUOTE);
            } else {
                quoted = !quoted;
            }
        } else {
            field.push(c);
        }
    }
    emit(&field);
    !quoted
}

fn append(line: &mut Vec<u32>, field: &[u32], delimiter: u32) {
    if !field
        .iter()
        .any(|&c| c == QUOTE || c == LF || c == delimiter)
    {
        line.extend_from_slice(field);
        return;
    }
    line.push(QUOTE);
    for &c in field {
        if c == QUOTE {
            line.push(QUOTE);
        }
        line.push(c);
    }
    line.push(QUOTE);
}

type Emit = extern "C" fn(*mut c_void, *const u32, usize);

#[no_mangle]
unsafe extern "C" fn rd_io_csv_continues(text: *const u32, len: usize) -> bool {
    unsafe { input(text, len) }
        .iter()
        .filter(|&&c| c == QUOTE)
        .count()
        % 2
        != 0
}

#[no_mangle]
unsafe extern "C" fn rd_io_csv_parse(
    text: *const u32,
    len: usize,
    delimiter: u32,
    emit: Emit,
    ctx: *mut c_void,
) -> bool {
    parse(unsafe { input(text, len) }, delimiter, |field| {
        emit(ctx, field.as_ptr(), field.len())
    })
}

#[no_mangle]
unsafe extern "C" fn rd_io_csv_encode(
    fields: *const Field,
    len: usize,
    delimiter: u32,
    emit: Emit,
    ctx: *mut c_void,
) {
    let mut line = Vec::new();
    for (i, field) in unsafe { input(fields, len) }.iter().enumerate() {
        if i != 0 {
            line.push(delimiter);
        }
        append(
            &mut line,
            unsafe { input(field.data, field.len) },
            delimiter,
        );
    }
    emit(ctx, line.as_ptr(), line.len());
}

#[test]
fn quoted_lines() {
    let mut encoded = Vec::new();
    let delimiter = ';' as u32;
    let fields =
        ["", "a;😊", "a\nb", "x\"y", ""].map(|s| s.chars().map(u32::from).collect::<Vec<_>>());
    for (i, field) in fields.iter().enumerate() {
        if i > 0 {
            encoded.push(delimiter);
        }
        append(&mut encoded, field, delimiter);
    }
    let mut decoded = Vec::new();
    assert!(parse(&encoded, delimiter, |s| decoded.push(s.to_vec())));
    assert_eq!(fields.as_slice(), decoded);
    assert!(!parse(&[QUOTE], delimiter, |s| assert!(s.is_empty())));
}
