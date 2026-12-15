//**************************************************************************
//  mod.rs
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

mod case_mapping;
mod edit;
mod encoding;
mod fuzzy;
mod hash;
mod intern;
mod numeric;
mod path;
mod rich_text;
mod search;
mod split;
mod translation;
mod words;

// IO parsers share the engine's decimal conversion and end-pointer rules.
pub(crate) use numeric::{integer, parse_float};

// C++ may pass a null buffer for an empty String or Vector.
// The caller owns the buffer for the duration of the FFI call.
unsafe fn input<'a, T>(data: *const T, len: usize) -> &'a [T] {
    if len == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(data, len) }
    }
}

type Output = extern "C" fn(*mut std::ffi::c_void, usize) -> *mut u32;

// The allocator returns engine-owned storage with room for a trailing NUL.
unsafe fn write_output(output: Output, context: *mut std::ffi::c_void, value: &[u32]) {
    let dst = output(context, value.len());
    if !dst.is_null() {
        std::ptr::copy_nonoverlapping(value.as_ptr(), dst, value.len());
    }
}

#[repr(C)]
#[derive(Default)]
struct StringRange {
    start: i32,
    len: i32,
}
