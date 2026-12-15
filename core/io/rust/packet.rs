//**************************************************************************
//  packet.rs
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

use std::ffi::c_void;

// Read just the four-byte prefix, including when it wraps around the ring.
type Peek = extern "C" fn(*const c_void, i32, *mut u8);

fn frame_size(remaining: u32, header: [u8; 4]) -> Option<u32> {
    let len = u32::from_le_bytes(header);
    (len <= remaining.checked_sub(4)?).then_some(len)
}

#[no_mangle]
extern "C" fn rd_io_packet_scan(
    ctx: *const c_void,
    peek: Peek,
    available: i32,
    count: bool,
) -> i32 {
    let mut offset = 0;
    let mut packets = 0;
    while available - offset >= 4 {
        let mut header = [0; 4];
        peek(ctx, offset, header.as_mut_ptr());
        let Some(size) = frame_size((available - offset) as u32, header) else {
            break;
        };
        if !count {
            return size as i32;
        }
        offset += 4 + size as i32;
        packets += 1;
    }
    if count {
        packets
    } else {
        -1
    }
}

#[no_mangle]
unsafe extern "C" fn rd_io_packet_encode(
    dst: *mut u8,
    capacity: usize,
    src: *const u8,
    len: usize,
) -> bool {
    if len > (i32::MAX as usize - 4) || len + 4 > capacity || dst.is_null() || src.is_null() {
        return false;
    }
    unsafe {
        std::ptr::copy(src, dst.add(4), len);
        dst.cast::<[u8; 4]>().write((len as u32).to_le_bytes());
    }
    true
}

#[test]
fn partial_packets() {
    extern "C" fn peek(ctx: *const c_void, offset: i32, dst: *mut u8) {
        unsafe {
            std::ptr::copy_nonoverlapping(ctx.cast::<u8>().add(offset as usize), dst, 4);
        }
    }
    let mut data = [0u8; 11];
    assert!(unsafe { rd_io_packet_encode(data.as_mut_ptr(), 11, b"abc".as_ptr(), 3) });
    assert_eq!(&data[..7], b"\x03\0\0\0abc");
    let ctx = data.as_ptr().cast();
    assert_eq!(rd_io_packet_scan(ctx, peek, 6, false), -1);
    assert_eq!(rd_io_packet_scan(ctx, peek, 10, true), 1);
    assert_eq!(rd_io_packet_scan(ctx, peek, 11, true), 2);
    assert_eq!(frame_size(10, [255; 4]), None);
}
