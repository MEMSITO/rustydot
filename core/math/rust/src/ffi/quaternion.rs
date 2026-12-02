//**************************************************************************
//  quaternion.rs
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

//! C ABI adapter for the quaternion module.

use super::*;

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_length(a: *const Quaternion) -> Real {
    let a = unsafe { a.read() };
    a.length()
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_is_finite(a: *const Quaternion) -> bool {
    let a = unsafe { a.read() };
    a.is_finite()
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_get_axis(a: *const Quaternion, out: *mut Vector3) {
    let a = unsafe { a.read() };
    let value = a.get_axis(); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_get_angle(a: *const Quaternion) -> Real {
    let a = unsafe { a.read() };
    a.get_angle()
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_normalized(a: *const Quaternion, out: *mut Quaternion) {
    let a = unsafe { a.read() };
    let value = a.normalized(); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_log(a: *const Quaternion, out: *mut Quaternion) {
    let a = unsafe { a.read() };
    let value = a.log(); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_inverse(a: *const Quaternion, out: *mut Quaternion) {
    let a = unsafe { a.read() };
    let value = a.inverse(); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_is_normalized(a: *const Quaternion, tol: Real) -> bool {
    let a = unsafe { a.read() };
    a.is_normalized(tol)
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_exp(a: *const Quaternion, tol: Real, out: *mut Quaternion) {
    let a = unsafe { a.read() };
    let value = a.exp(tol); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_angle_to(a: *const Quaternion, b: *const Quaternion) -> Real {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    a.angle_to(b)
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_is_equal_approx(a: *const Quaternion, b: *const Quaternion) -> bool {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    a.is_equal_approx(b)
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_is_same(a: *const Quaternion, b: *const Quaternion) -> bool {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    a.is_same(b)
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_get_nearest_log(a: *const Quaternion, b: *const Quaternion, out: *mut Quaternion) {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    let value = a.get_nearest_log(b); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_slerp(a: *const Quaternion, b: *const Quaternion, t: Real, out: *mut Quaternion) {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    let value = a.slerp(b,t); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_slerpni(a: *const Quaternion, b: *const Quaternion, t: Real, out: *mut Quaternion) {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    let value = a.slerpni(b,t); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_normalize(a: *mut Quaternion) {
    unsafe { a.write(a.read().normalized()) };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_from_euler(e: *const Vector3, out: *mut Quaternion) {
    let e = unsafe { e.read() };
    let value = Quaternion::from_euler(e); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_from_axis_angle(axis: *const Vector3, angle: Real, out: *mut Quaternion) {
    let axis = unsafe { axis.read() };
    let value = Quaternion::from_axis_angle(axis,angle); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_spherical_cubic_interpolate(a: *const Quaternion, b: *const Quaternion, pre: *const Quaternion, post: *const Quaternion, t: Real, tol: Real, out: *mut Quaternion) {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    let pre = unsafe { pre.read() };
    let post = unsafe { post.read() };
    let value = a.spherical_cubic(b,pre,post,t,None,tol); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_spherical_cubic_interpolate_in_time(a: *const Quaternion, b: *const Quaternion, pre: *const Quaternion, post: *const Quaternion, t: Real, bt: Real, pt: Real, qt: Real, tol: Real, out: *mut Quaternion) {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    let pre = unsafe { pre.read() };
    let post = unsafe { post.read() };
    let value = a.spherical_cubic(b,pre,post,t,Some([bt,pt,qt]),tol); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_from_shortest_arc(a:*const Vector3,b:*const Vector3,out:*mut Quaternion){let a=unsafe{a.read()};let b=unsafe{b.read()};unsafe{out.write(Quaternion::from_shortest_arc(a,b));}}
