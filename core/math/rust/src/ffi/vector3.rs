//**************************************************************************
//  vector3.rs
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

//! C ABI adapter for the vector3 module.

use super::*;

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector3_snapped(v: *const Vector3, step: *const Vector3, out: *mut Vector3) { *out = (*v).snapped(*step); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector3_snappedf(v: *const Vector3, step: Real, out: *mut Vector3) { *out = (*v).snappedf(step); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector3_limit_length(v: *const Vector3, len: Real, out: *mut Vector3) { *out = (*v).limit_length(len); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector3_move_toward(v: *const Vector3, to: *const Vector3, delta: Real, out: *mut Vector3) { *out = (*v).move_toward(*to, delta); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector3_octahedron_encode(v: *const Vector3, out: *mut Vector2) { *out = (*v).octahedron_encode(); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector3_octahedron_decode(oct: *const Vector2, out: *mut Vector3) { *out = Vector3::octahedron_decode(*oct); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector3_octahedron_tangent_encode(v: *const Vector3, sign: f32, out: *mut Vector2) { *out = (*v).octahedron_tangent_encode(sign); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector3_octahedron_tangent_decode(oct: *const Vector2, r_sign: *mut f32, out: *mut Vector3) {
    let (v, sign) = Vector3::octahedron_tangent_decode(*oct);
    *out = v;
    *r_sign = sign;
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector3_is_equal_approx(a: *const Vector3, b: *const Vector3) -> bool { (*a).is_equal_approx(*b) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector3_is_same(a: *const Vector3, b: *const Vector3) -> bool { (*a).is_same(*b) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector3_is_zero_approx(v: *const Vector3) -> bool { (*v).is_zero_approx() }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_vector3_is_finite(v: *const Vector3) -> bool { (*v).is_finite() }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_vector3_cubic_interpolate(a: *const Vector3, b: *const Vector3, pre_a: *const Vector3, post_b: *const Vector3, weight: Real, out: *mut Vector3) {
    // Inputs are copied before writing out, which may alias an input.
    let value = unsafe { a.read().cubic_interpolate(b.read(), pre_a.read(), post_b.read(), weight) };
    unsafe { out.write(value) };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_vector3_cubic_interpolate_in_time(a: *const Vector3, b: *const Vector3, pre_a: *const Vector3, post_b: *const Vector3, weight: Real, b_t: Real, pre_a_t: Real, post_b_t: Real, out: *mut Vector3) {
    // Inputs are copied before writing out, which may alias an input.
    let value = unsafe { a.read().cubic_interpolate_in_time(b.read(), pre_a.read(), post_b.read(), weight, b_t, pre_a_t, post_b_t) };
    unsafe { out.write(value) };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_vector3_bezier_interpolate(a: *const Vector3, control_1: *const Vector3, control_2: *const Vector3, end: *const Vector3, t: Real, out: *mut Vector3) {
    // Inputs are copied before writing out, which may alias an input.
    let value = unsafe { a.read().bezier_interpolate(control_1.read(), control_2.read(), end.read(), t) };
    unsafe { out.write(value) };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_vector3_bezier_derivative(a: *const Vector3, control_1: *const Vector3, control_2: *const Vector3, end: *const Vector3, t: Real, out: *mut Vector3) {
    // Inputs are copied before writing out, which may alias an input.
    let value = unsafe { a.read().bezier_derivative(control_1.read(), control_2.read(), end.read(), t) };
    unsafe { out.write(value) };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_vector3_slerp(a: *const Vector3, to: *const Vector3, weight: Real, out: *mut Vector3) {
    // Inputs are copied before writing out, which may alias an input.
    let value = unsafe { a.read().slerp(to.read(), weight) };
    unsafe { out.write(value) };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_vector3_angle_to(a: *const Vector3, to: *const Vector3) -> Real {
    unsafe { a.read().angle_to(to.read()) }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_vector3_signed_angle_to(a: *const Vector3, to: *const Vector3, axis: *const Vector3) -> Real {
    unsafe { a.read().signed_angle_to(to.read(), axis.read()) }
}
