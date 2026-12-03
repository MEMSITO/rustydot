//**************************************************************************
//  memory.rs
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

// Godot owns these allocations, including their prepad layout and the CRT
// and profiler used to release them. Never construct a Rust Box or Vec from one.
use std::ptr;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

#[repr(C)]
struct Allocator {
    alloc: extern "C" fn(usize, bool) -> *mut u8,
    realloc: extern "C" fn(*mut u8, usize) -> *mut u8,
    free: extern "C" fn(*mut u8),
}

static USAGE: AtomicU64 = AtomicU64::new(0);
static PEAK: AtomicU64 = AtomicU64::new(0);

fn account(old: u64, new: u64) {
    if new > old {
        let delta = new - old;
        let total = USAGE.fetch_add(delta, Relaxed) + delta;
        PEAK.fetch_max(total, Relaxed);
    } else {
        USAGE.fetch_sub(old - new, Relaxed);
    }
}

#[no_mangle]
extern "C" fn godot_memory_usage(peak: bool) -> u64 {
    if peak {
        PEAK.load(Relaxed)
    } else {
        USAGE.load(Relaxed)
    }
}

#[no_mangle]
unsafe extern "C" fn godot_memory_alloc(
    allocator: &Allocator,
    bytes: usize,
    pad: usize,
    zero: bool,
    track: bool,
) -> *mut u8 {
    let Some(size) = bytes.checked_add(pad) else {
        return ptr::null_mut();
    };
    let base = (allocator.alloc)(size, zero);
    if base.is_null() || pad == 0 {
        return base;
    }
    base.cast::<u64>().write(bytes as u64);
    if track {
        account(0, bytes as u64);
    }
    base.add(pad)
}

#[no_mangle]
unsafe extern "C" fn godot_memory_realloc(
    allocator: &Allocator,
    data: *mut u8,
    bytes: usize,
    pad: usize,
    track: bool,
) -> *mut u8 {
    if data.is_null() {
        return godot_memory_alloc(allocator, bytes, pad, false, track);
    }
    let Some(size) = bytes.checked_add(pad) else {
        return ptr::null_mut();
    };
    let base = data.sub(pad);
    if pad == 0 {
        return (allocator.realloc)(base, bytes);
    }
    let old = base.cast::<u64>().read();
    if bytes == 0 {
        (allocator.free)(base);
        if track {
            account(old, 0);
        }
        return ptr::null_mut();
    }
    let resized = (allocator.realloc)(base, size);
    if resized.is_null() {
        return resized;
    }
    resized.cast::<u64>().write(bytes as u64);
    if track {
        account(old, bytes as u64);
    }
    resized.add(pad)
}

#[no_mangle]
unsafe extern "C" fn godot_memory_free(
    allocator: &Allocator,
    data: *mut u8,
    pad: usize,
    track: bool,
) {
    let base = data.sub(pad);
    if track {
        account(base.cast::<u64>().read(), 0);
    }
    (allocator.free)(base);
}

#[no_mangle]
unsafe extern "C" fn godot_memory_aligned_alloc(
    allocator: &Allocator,
    bytes: usize,
    alignment: usize,
) -> *mut u8 {
    // Offset is stored as a u32 immediately before the aligned pointer.
    if !alignment.is_power_of_two() || alignment > u32::MAX as usize {
        return ptr::null_mut();
    }
    let header = size_of::<u32>();
    let Some(size) = bytes
        .checked_add(alignment - 1)
        .and_then(|n| n.checked_add(header))
    else {
        return ptr::null_mut();
    };
    let base = (allocator.alloc)(size, false);
    if base.is_null() {
        return base;
    }
    let start = base.add(header);
    let aligned = start.add(start.align_offset(alignment));
    aligned
        .sub(header)
        .cast::<u32>()
        .write_unaligned(aligned.offset_from(base) as u32);
    aligned
}

#[no_mangle]
unsafe extern "C" fn godot_memory_aligned_free(allocator: &Allocator, data: *mut u8) {
    let offset = data.sub(size_of::<u32>()).cast::<u32>().read_unaligned();
    (allocator.free)(data.sub(offset as usize));
}

#[no_mangle]
unsafe extern "C" fn godot_memory_aligned_realloc(
    allocator: &Allocator,
    data: *mut u8,
    bytes: usize,
    previous: usize,
    alignment: usize,
) -> *mut u8 {
    let new = godot_memory_aligned_alloc(allocator, bytes, alignment);
    if !data.is_null() && !new.is_null() {
        ptr::copy_nonoverlapping(data, new, bytes.min(previous));
        godot_memory_aligned_free(allocator, data);
    }
    new
}
