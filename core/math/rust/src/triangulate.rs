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

// ============================================================================
// Ear-clipping polygon triangulation for Godot.
// Ported from core/math/triangulate.cpp.
// ============================================================================

use crate::aabb::{Real, CMP_EPSILON};
use crate::vector2::Vector2;

#[inline]
pub fn get_area(contour: &[Vector2]) -> Real {
    let n = contour.len();
    if n == 0 {
        return 0.0;
    }

    let mut area: Real = 0.0;
    let mut p = n - 1;
    for q in 0..n {
        area += contour[p].cross(contour[q]);
        p = q;
    }
    area * 0.5
}

/* `is_inside_triangle` decides if point P is inside triangle A, B, C.
 * The edge comparison intentionally matches the original C++ implementation. */
#[inline]
pub fn is_inside_triangle(
    ax: Real, ay: Real, bx: Real, by: Real, cx: Real, cy: Real,
    px: Real, py: Real, include_edges: bool,
) -> bool {
    let abx = cx - bx;
    let aby = cy - by;
    let bbx = ax - cx;
    let bby = ay - cy;
    let cbx = bx - ax;
    let cby = by - ay;
    let apx = px - ax;
    let apy = py - ay;
    let bpx = px - bx;
    let bpy = py - by;
    let cpx = px - cx;
    let cpy = py - cy;

    let a_cross_bp = abx * bpy - aby * bpx;
    let c_cross_ap = cbx * apy - cby * apx;
    let b_cross_cp = bbx * cpy - bby * cpx;

    if include_edges {
        a_cross_bp > 0.0 && b_cross_cp > 0.0 && c_cross_ap > 0.0
    } else {
        a_cross_bp >= 0.0 && b_cross_cp >= 0.0 && c_cross_ap >= 0.0
    }
}

fn snip(contour: &[Vector2], u: usize, v: usize, w: usize, values: &[usize], relaxed: bool) -> bool {
    let a = contour[values[u]];
    let b = contour[values[v]];
    let c = contour[values[w]];

    // C++ stores this threshold as float, even in double-precision builds.
    let threshold: f32 = if relaxed { -(CMP_EPSILON as f32) } else { CMP_EPSILON as f32 };
    let area = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
    if (threshold as Real) > area {
        return false;
    }

    for p in 0..values.len() {
        if p == u || p == v || p == w {
            continue;
        }
        let point = contour[values[p]];
        if is_inside_triangle(a.x, a.y, b.x, b.y, c.x, c.y, point.x, point.y, relaxed) {
            return false;
        }
    }
    true
}

pub fn triangulate(contour: &[Vector2], result: &mut Vec<i32>) -> bool {
    let n = contour.len();
    if n < 3 || n > i32::MAX as usize {
        return false;
    }

    // The working index list is ordered counter-clockwise.
    let mut values: Vec<usize> = if get_area(contour) > 0.0 {
        (0..n).collect()
    } else {
        (0..n).rev().collect()
    };

    let mut relaxed = false;
    let mut nv = n;
    let mut count = 2 * nv;
    let mut v = nv - 1;

    while nv > 2 {
        if count <= 0 {
            if relaxed {
                return false;
            }
            count = 2 * nv;
            relaxed = true;
        } else {
            count -= 1;
        }

        let u = if v >= nv { 0 } else { v };
        v = u + 1;
        if v >= nv { v = 0; }
        let mut w = v + 1;
        if w >= nv { w = 0; }

        if snip(contour, u, v, w, &values, relaxed) {
            result.push(values[u] as i32);
            result.push(values[v] as i32);
            result.push(values[w] as i32);

            values.remove(v);
            nv -= 1;
            count = 2 * nv;
        }
    }
    true
}

// ============================================================================
// C ABI bridge. Vector2 is layout-compatible with Godot's C++ Vector2.
// ============================================================================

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
