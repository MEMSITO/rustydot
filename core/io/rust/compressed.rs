//**************************************************************************
//  compressed.rs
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
use std::ptr;

// GCMP always writes a final block, even for an exact multiple of the block size.
#[no_mangle]
extern "C" fn rd_io_block_count(total: u64, size: u32) -> u32 {
    total
        .checked_div(u64::from(size))
        .and_then(|n| u32::try_from(n).ok())
        .and_then(|n| n.checked_add(1))
        .unwrap_or(0)
}

#[no_mangle]
extern "C" fn rd_io_block_length(total: u64, size: u32, index: u32) -> u32 {
    total
        .saturating_sub(u64::from(index) * u64::from(size))
        .min(u64::from(size)) as u32
}

type Load = extern "C" fn(*const c_void, u32, u32) -> *const u8;

// Only the current block is borrowed. Loading the next one may invalidate
// the pointer, so the copy must finish before calling back into the codec.
#[no_mangle]
unsafe extern "C" fn rd_io_compressed_read(
    total: u64,
    size: u32,
    pos: u64,
    dst: *mut u8,
    requested: u64,
    load: Load,
    ctx: *const c_void,
) -> i64 {
    let count = total.saturating_sub(pos).min(requested);
    if count == 0 {
        return 0;
    }
    if size == 0 || total > u32::MAX as u64 || count > isize::MAX as u64 || dst.is_null() {
        return -1;
    }
    let mut copied = 0;
    while copied < count {
        let at = pos + copied;
        let index = (at / u64::from(size)) as u32;
        let offset = at % u64::from(size);
        let length = rd_io_block_length(total, size, index);
        let src = load(ctx, index, length);
        if src.is_null() {
            return -1;
        }
        let part = (u64::from(length) - offset).min(count - copied);
        unsafe {
            ptr::copy(
                src.add(offset as usize),
                dst.add(copied as usize),
                part as usize,
            );
        }
        copied += part;
    }
    copied as i64
}

#[test]
fn crossing_blocks() {
    extern "C" fn load(_: *const c_void, i: u32, size: u32) -> *const u8 {
        match (i, size) {
            (0, 4) => b"abcd".as_ptr(),
            (1, 4) => b"efgh".as_ptr(),
            (2, 2) => b"ij".as_ptr(),
            _ => ptr::null(),
        }
    }
    assert_eq!(rd_io_block_count(8, 4), 3);
    assert_eq!(rd_io_block_length(8, 4, 2), 0);
    assert_eq!(rd_io_block_count(4, 0), 0);
    let mut out = [0; 8];
    let n = unsafe { rd_io_compressed_read(10, 4, 3, out.as_mut_ptr(), 8, load, ptr::null()) };
    assert_eq!(n, 7);
    assert_eq!(&out[..7], b"defghij");
}

// The codec adapter reports how many bytes it produced and whether it
// reached the end of the stream. Both adapters use zlib status codes.
const Z_OK: i32 = 0;
const Z_STREAM_END: i32 = 1;
const Z_DATA_ERROR: i32 = -3;
const Z_MEM_ERROR: i32 = -4;
const Z_BUF_ERROR: i32 = -5;

fn decompress(
    limit: i64,
    chunk: i32,
    mut step: impl FnMut(usize, usize) -> (i32, usize),
) -> Result<usize, i32> {
    if chunk <= 0 {
        return Err(Z_BUF_ERROR);
    }
    let mut written = 0usize;
    loop {
        // Reserve a single extra byte to distinguish exact fit from overflow,
        // even when a decoder needs a last call to consume the trailer.
        let space = if limit < 0 {
            chunk as usize
        } else {
            (limit as u64 - written as u64 + 1).min(chunk as u64) as usize
        };
        if written > isize::MAX as usize - space {
            return Err(Z_MEM_ERROR);
        }
        let (status, n) = step(written, space);
        if status != Z_OK && status != Z_STREAM_END {
            return Err(status);
        }
        if n > space {
            return Err(Z_DATA_ERROR);
        }
        written += n;
        if limit >= 0 && written as u64 > limit as u64 {
            return Err(Z_BUF_ERROR);
        }
        if status == Z_STREAM_END {
            return Ok(written);
        }
        if n == 0 {
            return Err(Z_BUF_ERROR);
        }
    }
}

type Resize = extern "C" fn(*mut c_void, usize) -> *mut u8;
type Decode = extern "C" fn(*mut c_void, *mut u8, usize, *mut usize) -> i32;

#[no_mangle]
extern "C" fn rd_io_decompress(
    limit: i64,
    chunk: i32,
    output: *mut c_void,
    resize: Resize,
    codec: *mut c_void,
    decode: Decode,
) -> i32 {
    let result = decompress(limit, chunk, |offset, capacity| {
        let ptr = resize(output, offset + capacity);
        if ptr.is_null() {
            return (Z_MEM_ERROR, 0);
        }
        let mut count = 0;
        let status = decode(codec, ptr.wrapping_add(offset), capacity, &mut count);
        (status, count)
    });
    match result {
        Ok(n) => {
            resize(output, n);
            Z_OK
        }
        Err(code) => {
            resize(output, 0);
            code
        }
    }
}

#[test]
fn output_limit() {
    for size in [0, 1, 4, 5, 8, 100] {
        let decode = |offset: usize, space: usize| {
            let n = space.min(size - offset);
            (
                if offset + n == size {
                    Z_STREAM_END
                } else {
                    Z_OK
                },
                n,
            )
        };
        assert_eq!(decompress(size as i64, 4, decode), Ok(size));
        assert_eq!(decompress(-1, 4, decode), Ok(size));
        if size > 0 {
            assert_eq!(decompress(size as i64 - 1, 4, decode), Err(Z_BUF_ERROR));
        }
    }
    assert_eq!(decompress(-1, 4, |_, _| (Z_OK, 0)), Err(Z_BUF_ERROR));
    assert_eq!(
        decompress(-1, 4, |_, _| (Z_DATA_ERROR, 0)),
        Err(Z_DATA_ERROR)
    );
}
