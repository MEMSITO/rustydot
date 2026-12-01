//**************************************************************************
//  aabb.rs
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

//! C ABI adapter for the aabb module.

use super::*;

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_get_volume(aabb: *const Aabb) -> Real {
    (*aabb).get_volume()
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_is_equal_approx(a: *const Aabb, b: *const Aabb) -> bool {
    (*a).is_equal_approx(&*b)
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_is_same(a: *const Aabb, b: *const Aabb) -> bool {
    (*a).is_same(&*b)
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_is_finite(aabb: *const Aabb) -> bool {
    (*aabb).is_finite()
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_intersects(a: *const Aabb, b: *const Aabb) -> bool {
    (*a).intersects(&*b)
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_intersects_inclusive(a: *const Aabb, b: *const Aabb) -> bool {
    (*a).intersects_inclusive(&*b)
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_encloses(a: *const Aabb, b: *const Aabb) -> bool {
    (*a).encloses(&*b)
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_merge_with(aabb: *mut Aabb, other: *const Aabb) {
    (*aabb).merge_with(&*other);
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_intersection(a: *const Aabb, b: *const Aabb, out: *mut Aabb) {
    out.write((*a).intersection(&*b));
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_smits_intersect_ray(
    aabb: *const Aabb,
    from: *const Vector3,
    dir: *const Vector3,
    t0: Real,
    t1: Real,
) -> bool {
    (*aabb).smits_intersect_ray(*from, *dir, t0, t1)
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_find_intersects_ray(
    aabb: *const Aabb,
    from: *const Vector3,
    dir: *const Vector3,
    r_inside: *mut bool,
    r_intersection_point: *mut Vector3,
    r_normal: *mut Vector3,
) -> bool {
    (*aabb).find_intersects_ray(
        *from,
        *dir,
        &mut *r_inside,
        r_intersection_point.as_mut(),
        r_normal.as_mut(),
    )
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_intersects_segment(
    aabb: *const Aabb,
    from: *const Vector3,
    to: *const Vector3,
    r_intersection_point: *mut Vector3,
    r_normal: *mut Vector3,
) -> bool {
    (*aabb).intersects_segment(
        *from,
        *to,
        r_intersection_point.as_mut(),
        r_normal.as_mut(),
    )
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_intersects_plane(aabb: *const Aabb, plane: *const Plane) -> bool {
    (*aabb).intersects_plane(&*plane)
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_intersects_convex_shape(
    aabb: *const Aabb,
    planes: *const Plane,
    plane_count: i32,
    points: *const Vector3,
    point_count: i32,
) -> bool {
    let planes_slice = if planes.is_null() || plane_count <= 0 {
        &[]
    } else {
        std::slice::from_raw_parts(planes, plane_count as usize)
    };
    let points_slice = if points.is_null() || point_count <= 0 {
        &[]
    } else {
        std::slice::from_raw_parts(points, point_count as usize)
    };
    (*aabb).intersects_convex_shape(planes_slice, points_slice)
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_inside_convex_shape(
    aabb: *const Aabb,
    planes: *const Plane,
    plane_count: i32,
) -> bool {
    let planes_slice = if planes.is_null() || plane_count <= 0 {
        &[]
    } else {
        std::slice::from_raw_parts(planes, plane_count as usize)
    };
    (*aabb).inside_convex_shape(planes_slice)
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_has_point(aabb: *const Aabb, point: *const Vector3) -> bool {
    (*aabb).has_point(*point)
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_get_support(aabb: *const Aabb, dir: *const Vector3, out: *mut Vector3) {
    out.write((*aabb).get_support(*dir));
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_get_longest_axis(aabb: *const Aabb, out: *mut Vector3) {
    out.write((*aabb).get_longest_axis());
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_get_longest_axis_index(aabb: *const Aabb) -> i32 {
    (*aabb).get_longest_axis_index()
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_get_longest_axis_size(aabb: *const Aabb) -> Real {
    (*aabb).get_longest_axis_size()
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_get_shortest_axis(aabb: *const Aabb, out: *mut Vector3) {
    out.write((*aabb).get_shortest_axis());
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_get_shortest_axis_index(aabb: *const Aabb) -> i32 {
    (*aabb).get_shortest_axis_index()
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_get_shortest_axis_size(aabb: *const Aabb) -> Real {
    (*aabb).get_shortest_axis_size()
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_grow_by(aabb: *mut Aabb, amount: Real) {
    (*aabb).grow_by(amount);
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_get_edge(
    aabb: *const Aabb,
    edge: i32,
    r_from: *mut Vector3,
    r_to: *mut Vector3,
) -> bool {
    if let Some((from, to)) = (*aabb).get_edge(edge) {
        if !r_from.is_null() {
            *r_from = from;
        }
        if !r_to.is_null() {
            *r_to = to;
        }
        true
    } else {
        false
    }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_get_endpoint(
    aabb: *const Aabb,
    point: i32,
    r_endpoint: *mut Vector3,
) -> bool {
    if let Some(ep) = (*aabb).get_endpoint(point) {
        if !r_endpoint.is_null() {
            *r_endpoint = ep;
        }
        true
    } else {
        false
    }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_expand_to(aabb: *mut Aabb, vector: *const Vector3) {
    let vector = *vector;
    (*aabb).expand_to(vector);
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_project_range_in_plane(
    aabb: *const Aabb,
    plane: *const Plane,
    r_min: *mut Real,
    r_max: *mut Real,
) {
    let (min, max) = (*aabb).project_range_in_plane(&*plane);
    if !r_min.is_null() {
        *r_min = min;
    }
    if !r_max.is_null() {
        *r_max = max;
    }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_aabb_quantize(aabb: *mut Aabb, unit: Real) {
    (*aabb).quantize(unit);
}
