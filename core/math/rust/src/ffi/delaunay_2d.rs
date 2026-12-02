//**************************************************************************
//  delaunay_2d.rs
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

use super::*;
use core::ffi::c_void;
type Emit = unsafe extern "C" fn(*mut c_void, *const Triangle, usize);

/// # Safety
/// Input and output must be valid; callback borrows the result only for the call.
#[no_mangle]
pub unsafe extern "C" fn godot_delaunay_2d_triangulate(points: *const Vector2, count: usize, context: *mut c_void, emit: Emit) {
    if points.is_null() || count <= 2 || count > (i32::MAX - 3) as usize || count > isize::MAX as usize / core::mem::size_of::<Vector2>() { return; }
    let result = triangulate(core::slice::from_raw_parts(points, count));
    if !result.is_empty() { emit(context, result.as_ptr(), result.len()); }
}

/// # Safety
/// Input and output must be valid for their indicated sizes.
#[no_mangle]
pub unsafe extern "C" fn godot_delaunay_2d_create_triangle(points: *const Vector2, count: usize, a: i32, b: i32, c: i32, out: *mut Triangle) -> bool {
    if points.is_null() || out.is_null() || count > isize::MAX as usize / core::mem::size_of::<Vector2>() || [a,b,c].iter().any(|&i| i < 0 || i as usize >= count) { return false; }
    out.write(create_triangle(core::slice::from_raw_parts(points, count), [a,b,c]));
    true
}
