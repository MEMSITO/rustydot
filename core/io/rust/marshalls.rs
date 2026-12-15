//**************************************************************************
//  marshalls.rs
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
use std::ptr;

#[no_mangle]
pub(super) extern "C" fn rd_io_padding(alignment: u32, position: u64) -> u32 {
    if alignment == 0 {
        return 0;
    }
    let rest = (position % u64::from(alignment)) as u32;
    if rest == 0 {
        0
    } else {
        alignment - rest
    }
}

#[no_mangle]
unsafe extern "C" fn rd_io_pck_key(text: *const u32, len: usize, key: *mut [u8; 32]) -> bool {
    if len != 64 {
        return false;
    }
    let mut bytes = [0; 32];
    let hex = |c| char::from_u32(c).and_then(|ch| ch.to_digit(16));
    for (byte, pair) in bytes
        .iter_mut()
        .zip(unsafe { input(text, len) }.chunks_exact(2))
    {
        let (Some(hi), Some(lo)) = (hex(pair[0]), hex(pair[1])) else {
            return false;
        };
        *byte = (hi * 16 + lo) as u8;
    }
    unsafe {
        key.write(bytes);
    }
    true
}

// Packed array headers store the number of elements, not scalar components.
// The length reported by encode_variant/decode_variant is a signed int.
fn packed_size(count: usize, components: usize, width: usize) -> Option<usize> {
    if !(1..=4).contains(&components) || !matches!(width, 1 | 4 | 8) {
        return None;
    }
    let payload = count.checked_mul(components * width)?;
    let bytes = payload.checked_add(7)? & !3;
    (bytes <= i32::MAX as usize).then_some(bytes)
}

#[no_mangle]
unsafe extern "C" fn rd_io_packed_size(
    src: *const u8,
    len: usize,
    components: usize,
    width: usize,
    count: *mut i32,
) -> i32 {
    if len < 4 {
        return -1;
    }
    let n = u32::from_le_bytes(unsafe { src.cast::<[u8; 4]>().read() }) as usize;
    let Some(size) = packed_size(n, components, width) else {
        return -1;
    };
    if size > len {
        return -1;
    }
    unsafe {
        count.write(n as i32);
    }
    size as i32
}

// Same-width scalars are bit-preserving, including signed zero and NaN payloads.
// Reversing each component is symmetric between native and little endian.
unsafe fn copy_scalars(src: *const u8, dst: *mut u8, n: usize, width: usize) {
    if n == 0 {
        return;
    }
    unsafe { ptr::copy(src, dst, n * width) };
    if cfg!(target_endian = "big") && width > 1 {
        let bytes = unsafe { std::slice::from_raw_parts_mut(dst, n * width) };
        for scalar in bytes.chunks_exact_mut(width) {
            scalar.reverse();
        }
    }
}

#[no_mangle]
unsafe extern "C" fn rd_io_packed_encode(
    src: *const u8,
    count: usize,
    components: usize,
    width: usize,
    dst: *mut u8,
) -> i32 {
    let Some(size) = packed_size(count, components, width) else {
        return -1;
    };
    if !dst.is_null() {
        let end = 4 + count * components * width;
        unsafe {
            dst.cast::<[u8; 4]>().write((count as u32).to_le_bytes());
            copy_scalars(src, dst.add(4), count * components, width);
            ptr::write_bytes(dst.add(end), 0, size - end);
        }
    }
    size as i32
}

// Caller checks the source size before allocation. Only floating-point vectors
// have a wire precision that can differ from the destination component size.
#[no_mangle]
unsafe extern "C" fn rd_io_unpack_scalars(
    src: *const u8,
    dst: *mut u8,
    count: usize,
    wire: usize,
    native: usize,
) {
    if wire == native {
        unsafe { copy_scalars(src, dst, count, wire) };
    } else if wire == 4 && native == 8 {
        for i in 0..count {
            unsafe {
                let bytes = src.add(i * 4).cast::<[u8; 4]>().read();
                dst.add(i * 8)
                    .cast::<f64>()
                    .write_unaligned(f32::from_le_bytes(bytes) as f64);
            }
        }
    } else if wire == 8 && native == 4 {
        for i in 0..count {
            unsafe {
                let bytes = src.add(i * 8).cast::<[u8; 8]>().read();
                dst.add(i * 4)
                    .cast::<f32>()
                    .write_unaligned(f64::from_le_bytes(bytes) as f32);
            }
        }
    }
}

#[test]
fn array_lengths() {
    assert_eq!(packed_size(usize::MAX, 4, 8), None);
    assert_eq!(packed_size(i32::MAX as usize, 1, 1), None);
    let mut encoded = [255; 8];
    let mut count = 0;
    unsafe {
        assert_eq!(
            rd_io_packed_encode(b"abc".as_ptr(), 3, 1, 1, encoded.as_mut_ptr()),
            8
        );
        assert_eq!(&encoded, b"\x03\0\0\0abc\0");
        assert_eq!(rd_io_packed_size(encoded.as_ptr(), 7, 1, 1, &mut count), -1);
        assert_eq!(rd_io_packed_size(encoded.as_ptr(), 8, 1, 1, &mut count), 8);
    }
    assert_eq!(count, 3);
}

#[test]
fn vector_precision() {
    let values = [-0.0f64, 1.25, -7.5];
    let mut wire = [0; 28];
    let mut decoded = [0f32; 3];
    unsafe {
        assert_eq!(
            rd_io_packed_encode(values.as_ptr().cast(), 1, 3, 8, wire.as_mut_ptr()),
            28
        );
        assert_eq!(&wire[12..20], &1.25f64.to_le_bytes());
        rd_io_unpack_scalars(wire[4..].as_ptr(), decoded.as_mut_ptr().cast(), 3, 8, 4);
    }
    assert_eq!(decoded, [-0., 1.25, -7.5]);
    assert!(decoded[0].is_sign_negative());
    assert_eq!(rd_io_padding(16, 1u64 << 34), 0);
    assert_eq!(rd_io_padding(3, (1u64 << 34) + 1), 1);
}
