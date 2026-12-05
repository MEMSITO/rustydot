//**************************************************************************
//  hash.rs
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

unsafe fn djb2<T: Into<u32> + Copy>(mut src: *const T, len: i64) -> u32 {
    let mut h = 5381u32;
    if len >= 0 {
        for &c in input(src, len as usize) {
            h = h.wrapping_mul(33).wrapping_add(c.into());
        }
    } else {
        loop {
            let c = (*src).into();
            if c == 0 {
                break;
            }
            h = h.wrapping_mul(33).wrapping_add(c);
            src = src.add(1);
        }
    }
    h
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_hash8(src: *const u8, len: i64) -> u32 {
    djb2(src, len)
}
#[no_mangle]
pub unsafe extern "C" fn rd_string_hash16(src: *const u16, len: i64) -> u32 {
    djb2(src, len)
}
#[no_mangle]
pub unsafe extern "C" fn rd_string_hash32(src: *const u32, len: i64) -> u32 {
    djb2(src, len)
}
#[no_mangle]
pub unsafe extern "C" fn rd_string_hash64(mut src: *const u32) -> u64 {
    let mut h = 5381u64;
    while *src != 0 {
        h = h.wrapping_mul(33).wrapping_add(u64::from(*src));
        src = src.add(1);
    }
    h
}
