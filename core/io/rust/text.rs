//**************************************************************************
//  text.rs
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

// FileAccess implementations determine when EOF and errors become visible.
// A CR requires lookahead and possibly a seek, so the bridge handles that read.
type Next = extern "C" fn(*const c_void) -> i32;
type Bytes = extern "C" fn(*mut c_void, *const u8, usize);

fn read(mut next: impl FnMut() -> i32, token: bool, mut emit: impl FnMut(&[u8])) {
    let mut stack = [0; 256];
    let mut written = 0;
    let mut heap = Vec::new();
    loop {
        let c = next();
        if c < 0 {
            break;
        }
        if token {
            if c <= 32 {
                if written == 0 {
                    continue;
                }
                break;
            }
        } else if matches!(c, 0 | 10 | 13) {
            break;
        }
        if written < stack.len() {
            stack[written] = c as u8;
        } else {
            if written == stack.len() {
                heap.extend_from_slice(&stack);
            }
            heap.push(c as u8);
        }
        written += 1;
    }
    if written <= stack.len() {
        emit(&stack[..written]);
    } else {
        emit(&heap);
    }
}

#[no_mangle]
extern "C" fn rd_io_read_text(
    file: *const c_void,
    next: Next,
    token: bool,
    emit: Bytes,
    ctx: *mut c_void,
) {
    read(|| next(file), token, |s| emit(ctx, s.as_ptr(), s.len()));
}

type Emit = extern "C" fn(*mut c_void, *const u32, usize);

fn section(name: &[u32], first: bool, escaped: bool) -> Vec<u32> {
    let mut text = Vec::with_capacity(name.len() + 5);
    if !first {
        text.push(10);
    }
    if !name.is_empty() {
        text.push(b'[' as u32);
        for &c in name {
            if escaped && c == b']' as u32 {
                text.push(b'\\' as u32);
            }
            text.push(c);
        }
        text.extend([b']' as u32, 10, 10]);
    }
    text
}

#[no_mangle]
unsafe extern "C" fn rd_io_config_section(
    name: *const u32,
    len: usize,
    first: bool,
    escaped: bool,
    emit: Emit,
    ctx: *mut c_void,
) {
    let text = section(unsafe { input(name, len) }, first, escaped);
    if !text.is_empty() {
        emit(ctx, text.as_ptr(), text.len());
    }
}

#[no_mangle]
unsafe extern "C" fn rd_io_config_entry(
    key: *const u32,
    key_len: usize,
    value: *const u32,
    value_len: usize,
    emit: Emit,
    ctx: *mut c_void,
) {
    let mut text = Vec::with_capacity(key_len + value_len + 2);
    text.extend_from_slice(unsafe { input(key, key_len) });
    text.push(b'=' as u32);
    text.extend_from_slice(unsafe { input(value, value_len) });
    text.push(10);
    emit(ctx, text.as_ptr(), text.len());
}

#[test]
fn text_boundaries() {
    let scan = |s: &[u8], token| {
        let mut iter = s.iter();
        let mut result = Vec::new();
        read(
            || iter.next().map_or(-1, |&b| b as i32),
            token,
            |text| result.extend_from_slice(text),
        );
        result
    };
    for n in [0, 1, 255, 256, 257, 512, 4096] {
        let text = vec![b'a'; n];
        assert_eq!(scan(&text, false), text);
    }
    assert_eq!(scan(b" \t a b", true), b"a");
    assert_eq!(scan(b"line\r\nline2", false), b"line");
    let chars = |s: &str| s.chars().map(u32::from).collect::<Vec<_>>();
    assert_eq!(section(&chars("a]b"), false, true), chars("\n[a\\]b]\n\n"));
}
