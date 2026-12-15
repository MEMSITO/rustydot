//**************************************************************************
//  translation.rs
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

// Gettext MO context, singular and plural strings share one byte buffer.
type Emit = extern "C" fn(*mut c_void, i32, *const u8, usize);

fn messages(data: &[u8], original: bool, mut emit: impl FnMut(i32, &[u8])) {
    let mut data = data;
    if original {
        if let Some(i) = data.iter().position(|&c| c == 4) {
            emit(-1, &data[..i]);
            data = &data[i + 1..];
        }
    }
    for (i, part) in data.split(|&c| c == 0).enumerate() {
        emit(i as i32, part);
    }
}

#[no_mangle]
unsafe extern "C" fn rd_io_mo_messages(
    text: *const u8,
    len: usize,
    original: bool,
    emit: Emit,
    ctx: *mut c_void,
) {
    messages(unsafe { input(text, len) }, original, |index, part| {
        emit(ctx, index, part.as_ptr(), part.len())
    });
}

#[no_mangle]
unsafe extern "C" fn rd_io_po_quote(text: *const u32, len: usize) -> i32 {
    let mut escaped = false;
    for (i, &c) in unsafe { input(text, len) }.iter().enumerate() {
        if !escaped && c == b'"' as u32 {
            return i as i32;
        }
        escaped = !escaped && c == b'\\' as u32;
    }
    -1
}

type Compare = extern "C" fn(*const c_void, *const u32, usize) -> i32;

// Entries use "path:locale". The last separator follows any res:// or drive prefix.
// Equal partial matches prefer the last candidate, an exact match ends the search.
#[no_mangle]
unsafe extern "C" fn rd_io_remap(
    fields: *const Field,
    len: usize,
    compare: Compare,
    ctx: *const c_void,
    path_len: *mut i32,
) -> i32 {
    let mut best = 0;
    let mut result = -1;
    for (i, field) in unsafe { input(fields, len) }.iter().enumerate() {
        let text = unsafe { input(field.data, field.len) };
        let Some(split) = text.iter().rposition(|&c| c == b':' as u32) else {
            continue;
        };
        let locale = &text[split + 1..];
        let score = compare(ctx, locale.as_ptr(), locale.len());
        if score > 0 && score >= best {
            best = score;
            result = i as i32;
            unsafe { path_len.write(split as i32) };
            if score == 10 {
                break;
            }
        }
    }
    result
}

#[test]
fn gettext_strings() {
    let mut fields = Vec::new();
    messages(b"menu\x04cat\0cats", true, |i, s| {
        fields.push((i, s.to_vec()))
    });
    assert_eq!(
        fields,
        [
            (-1, b"menu".to_vec()),
            (0, b"cat".to_vec()),
            (1, b"cats".to_vec())
        ]
    );
    let text = r#"\"x\\""#.bytes().map(u32::from).collect::<Vec<_>>();
    assert_eq!(unsafe { rd_io_po_quote(text.as_ptr(), text.len()) }, 5);
}
