//**************************************************************************
//  vector2.rs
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

//! C ABI adapter for the vector2 module.

use super::*;

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_angle(v: *const Vector2) -> Real { (*v).angle() }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_from_angle(a: Real, out: *mut Vector2) { *out = Vector2::from_angle(a); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_length(v: *const Vector2) -> Real { (*v).length() }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_length_squared(v: *const Vector2) -> Real { (*v).length_squared() }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_normalize(v: *mut Vector2) { (*v).normalize(); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_normalized(v: *const Vector2, out: *mut Vector2) { *out = (*v).normalized(); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_is_normalized(v: *const Vector2) -> bool { (*v).is_normalized() }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_distance_to(a: *const Vector2, b: *const Vector2) -> Real { (*a).distance_to(*b) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_distance_squared_to(a: *const Vector2, b: *const Vector2) -> Real { (*a).distance_squared_to(*b) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_angle_to(a: *const Vector2, b: *const Vector2) -> Real { (*a).angle_to(*b) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_angle_to_point(a: *const Vector2, b: *const Vector2) -> Real { (*a).angle_to_point(*b) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_dot(a: *const Vector2, b: *const Vector2) -> Real { (*a).dot(*b) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_cross(a: *const Vector2, b: *const Vector2) -> Real { (*a).cross(*b) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_sign(v: *const Vector2, out: *mut Vector2) { *out = (*v).sign(); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_floor(v: *const Vector2, out: *mut Vector2) { *out = (*v).floor(); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_ceil(v: *const Vector2, out: *mut Vector2) { *out = (*v).ceil(); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_round(v: *const Vector2, out: *mut Vector2) { *out = (*v).round(); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_rotated(v: *const Vector2, a: Real, out: *mut Vector2) { *out = (*v).rotated(a); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_posmod(v: *const Vector2, m: Real, out: *mut Vector2) { *out = (*v).posmod(m); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_posmodv(v: *const Vector2, m: *const Vector2, out: *mut Vector2) { *out = (*v).posmodv(*m); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_project(v: *const Vector2, to: *const Vector2, out: *mut Vector2) { *out = (*v).project(*to); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_clamp(v: *const Vector2, min: *const Vector2, max: *const Vector2, out: *mut Vector2) { *out = (*v).clamp(*min, *max); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_clampf(v: *const Vector2, min: Real, max: Real, out: *mut Vector2) { *out = (*v).clampf(min, max); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_snapped(v: *const Vector2, step: *const Vector2, out: *mut Vector2) { *out = (*v).snapped(*step); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_snappedf(v: *const Vector2, step: Real, out: *mut Vector2) { *out = (*v).snappedf(step); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_limit_length(v: *const Vector2, len: Real, out: *mut Vector2) { *out = (*v).limit_length(len); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_move_toward(v: *const Vector2, to: *const Vector2, delta: Real, out: *mut Vector2) { *out = (*v).move_toward(*to, delta); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_slide(v: *const Vector2, n: *const Vector2, out: *mut Vector2) { *out = (*v).slide(*n); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_bounce(v: *const Vector2, n: *const Vector2, out: *mut Vector2) { *out = (*v).bounce(*n); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_reflect(v: *const Vector2, n: *const Vector2, out: *mut Vector2) { *out = (*v).reflect(*n); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_is_equal_approx(a: *const Vector2, b: *const Vector2) -> bool { (*a).is_equal_approx(*b) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_is_same(a: *const Vector2, b: *const Vector2) -> bool { (*a).is_same(*b) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_is_zero_approx(v: *const Vector2) -> bool { (*v).is_zero_approx() }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector2_is_finite(v: *const Vector2) -> bool { (*v).is_finite() }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_vector2_cubic_interpolate(a: *const Vector2, b: *const Vector2, pre_a: *const Vector2, post_b: *const Vector2, weight: Real, out: *mut Vector2) {
    // Inputs are copied before writing out, which may alias an input.
    let value = unsafe { a.read().cubic_interpolate(b.read(), pre_a.read(), post_b.read(), weight) };
    unsafe { out.write(value) };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_vector2_cubic_interpolate_in_time(a: *const Vector2, b: *const Vector2, pre_a: *const Vector2, post_b: *const Vector2, weight: Real, b_t: Real, pre_a_t: Real, post_b_t: Real, out: *mut Vector2) {
    // Inputs are copied before writing out, which may alias an input.
    let value = unsafe { a.read().cubic_interpolate_in_time(b.read(), pre_a.read(), post_b.read(), weight, b_t, pre_a_t, post_b_t) };
    unsafe { out.write(value) };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_vector2_bezier_interpolate(a: *const Vector2, control_1: *const Vector2, control_2: *const Vector2, end: *const Vector2, t: Real, out: *mut Vector2) {
    // Inputs are copied before writing out, which may alias an input.
    let value = unsafe { a.read().bezier_interpolate(control_1.read(), control_2.read(), end.read(), t) };
    unsafe { out.write(value) };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_vector2_bezier_derivative(a: *const Vector2, control_1: *const Vector2, control_2: *const Vector2, end: *const Vector2, t: Real, out: *mut Vector2) {
    // Inputs are copied before writing out, which may alias an input.
    let value = unsafe { a.read().bezier_derivative(control_1.read(), control_2.read(), end.read(), t) };
    unsafe { out.write(value) };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_vector2_slerp(a: *const Vector2, to: *const Vector2, weight: Real, out: *mut Vector2) {
    // Inputs are copied before writing out, which may alias an input.
    let value = unsafe { a.read().slerp(to.read(), weight) };
    unsafe { out.write(value) };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_vector2_is_normalized_with_tolerance(v: *const Vector2, tolerance: Real) -> bool {
    unsafe { v.read() }.is_normalized_with_tolerance(tolerance)
}
