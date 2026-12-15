//**************************************************************************
//  buffer.rs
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

use std::ptr;

// A file can be resized behind its cursor. Never subtract past the start or add past EOF.
#[no_mangle]
extern "C" fn rd_io_available(size: u64, position: u64, requested: u64) -> u64 {
    size.saturating_sub(position).min(requested)
}

fn range(size: u64, position: u64, requested: u64) -> Option<(usize, usize)> {
    let count = rd_io_available(size, position, requested);
    if count == 0 || position + count > isize::MAX as u64 {
        return None;
    }
    Some((position as usize, count as usize))
}

// Use raw copies: file storage and caller-provided views can overlap, and the
// engine may have allocated uninitialized space for the destination.
#[no_mangle]
unsafe extern "C" fn rd_io_read(
    data: *const u8,
    size: u64,
    position: u64,
    dst: *mut u8,
    requested: u64,
) -> u64 {
    let Some((start, count)) = range(size, position, requested) else {
        return 0;
    };
    if data.is_null() || dst.is_null() {
        return 0;
    }
    unsafe { ptr::copy(data.add(start), dst, count) };
    count as u64
}

#[no_mangle]
unsafe extern "C" fn rd_io_write(
    data: *mut u8,
    size: u64,
    position: u64,
    src: *const u8,
    requested: u64,
) -> u64 {
    let Some((start, count)) = range(size, position, requested) else {
        return 0;
    };
    if data.is_null() || src.is_null() {
        return 0;
    }
    unsafe { ptr::copy(src, data.add(start), count) };
    count as u64
}

#[test]
fn bounded_io() {
    let mut bytes = [1, 2, 3, 4];
    let mut out = [9; 3];
    unsafe {
        assert_eq!(
            rd_io_read(bytes.as_ptr(), 4, 2, out.as_mut_ptr(), u64::MAX),
            2
        );
        assert_eq!(out, [3, 4, 9]);
        assert_eq!(rd_io_write(bytes.as_mut_ptr(), 4, 1, bytes.as_ptr(), 4), 3);
        assert_eq!(bytes, [1, 1, 2, 3]);
        assert_eq!(rd_io_read(ptr::null(), 0, 0, ptr::null_mut(), 0), 0);
    }
    assert_eq!(range(4, 5, 1), None);
    assert_eq!(range(u64::MAX, u64::MAX - 2, 3), None);
}
