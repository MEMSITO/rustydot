//**************************************************************************
//  binary.rs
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

// Wire buffers may be unaligned. The largest supported scalar is 64 bits.
#[no_mangle]
unsafe extern "C" fn rd_io_load(src: *const u8, width: usize, big: bool) -> u64 {
    if width > 8 {
        return 0;
    }
    let src = unsafe { input(src, width) };
    let mut bytes = [0; 8];
    if big {
        bytes[8 - width..].copy_from_slice(src);
        u64::from_be_bytes(bytes)
    } else {
        bytes[..width].copy_from_slice(src);
        u64::from_le_bytes(bytes)
    }
}

#[no_mangle]
unsafe extern "C" fn rd_io_store(dst: *mut u8, width: usize, big: bool, value: u64) {
    if !(1..=8).contains(&width) {
        return;
    }
    // The engine can pass an uninitialized stack buffer.
    let bytes = if big {
        value.to_be_bytes()
    } else {
        value.to_le_bytes()
    };
    let start = if big { 8 - width } else { 0 };
    unsafe { std::ptr::copy_nonoverlapping(bytes[start..].as_ptr(), dst, width) };
}

// The property-list serializer accepts sizes through 2^32-1. Count and
// emit passes must agree at both the short-form and byte-width boundaries.
#[no_mangle]
unsafe extern "C" fn rd_io_asn1_length(size: usize, out: *mut u8) -> usize {
    let Ok(size) = u32::try_from(size) else {
        return 0;
    };
    let octets = (32 - size.leading_zeros()).div_ceil(8) as usize;
    let mut buf = [0; 5];
    let len = if size < 128 {
        buf[0] = size as u8;
        1
    } else {
        buf[0] = 0x80 | octets as u8;
        buf[1..=octets].copy_from_slice(&size.to_be_bytes()[4 - octets..]);
        1 + octets
    };
    if !out.is_null() {
        unsafe { std::ptr::copy_nonoverlapping(buf.as_ptr(), out, len) };
    }
    len
}

#[test]
fn wire_bytes() {
    let mut out = [0; 9];
    for width in 1..=8 {
        for big in [false, true] {
            let n = 0x123456789abcdef0u64 >> (8 * (8 - width));
            unsafe {
                rd_io_store(out[1..].as_mut_ptr(), width, big, n);
                assert_eq!(rd_io_load(out[1..].as_ptr(), width, big), n);
            }
        }
    }
    for (n, bytes) in [
        (127, &[127u8][..]),
        (128, &[129, 128]),
        (256, &[130, 1, 0]),
        (65536, &[131, 1, 0, 0]),
    ] {
        let len = unsafe { rd_io_asn1_length(n, out.as_mut_ptr()) };
        assert_eq!(&out[..len], bytes);
    }
}
