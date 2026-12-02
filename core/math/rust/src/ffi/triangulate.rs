//**************************************************************************
//  triangulate.rs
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

//! C ABI adapter for the triangulate module.

use super::*;

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_triangulate_get_area(contour: *const Vector2, len: usize) -> Real {
    if len == 0 { return 0.0; }
    if contour.is_null() { return 0.0; }
    get_area(std::slice::from_raw_parts(contour, len))
}

#[no_mangle]
pub extern "C" fn godot_triangulate_is_inside_triangle(
    ax: Real, ay: Real, bx: Real, by: Real, cx: Real, cy: Real,
    px: Real, py: Real, include_edges: bool,
) -> bool {
    is_inside_triangle(ax, ay, bx, by, cx, cy, px, py, include_edges)
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_triangulate_triangulate(
    contour: *const Vector2,
    len: usize,
    output: *mut i32,
    output_capacity: usize,
) -> bool {
    if len < 3 || len > i32::MAX as usize || contour.is_null() || output.is_null() {
        return false;
    }
    let required = match (len - 2).checked_mul(3) {
        Some(value) => value,
        None => return false,
    };
    if output_capacity < required {
        return false;
    }

    let points = std::slice::from_raw_parts(contour, len);
    let mut indices = Vec::with_capacity((len - 2) * 3);
    if !triangulate(points, &mut indices) || indices.len() > output_capacity {
        return false;
    }
    std::ptr::copy_nonoverlapping(indices.as_ptr(), output, indices.len());
    true
}
