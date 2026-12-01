//**************************************************************************
//  basis.rs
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

//! C ABI adapter for the basis module.

use super::*;

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_orthonormalized(a: *const Basis, out: *mut Basis) {
    let a = unsafe { a.read() };
    let value = a.orthonormalized(); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_orthogonalized(a: *const Basis, out: *mut Basis) {
    let a = unsafe { a.read() };
    let value = a.orthogonalized(); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_is_orthogonal(a: *const Basis) -> bool {
    let a = unsafe { a.read() };
    a.is_orthogonal()
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_is_orthonormal(a: *const Basis) -> bool {
    let a = unsafe { a.read() };
    a.is_orthonormal()
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_is_conformal(a: *const Basis) -> bool {
    let a = unsafe { a.read() };
    a.is_conformal()
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_is_diagonal(a: *const Basis) -> bool {
    let a = unsafe { a.read() };
    a.is_diagonal()
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_is_symmetric(a: *const Basis) -> bool {
    let a = unsafe { a.read() };
    a.is_symmetric()
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_is_rotation(a: *const Basis, tol: Real) -> bool {
    let a = unsafe { a.read() };
    a.is_rotation(tol)
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_transposed(a: *const Basis, out: *mut Basis) {
    let a = unsafe { a.read() };
    let value = a.transposed(); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_get_uniform_scale(a: *const Basis) -> Real {
    let a = unsafe { a.read() };
    a.get_uniform_scale()
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_get_scale(a: *const Basis, out: *mut Vector3) {
    let a = unsafe { a.read() };
    let value = a.get_scale(); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_get_scale_abs(a: *const Basis, out: *mut Vector3) {
    let a = unsafe { a.read() };
    let value = a.get_scale_abs(); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_get_scale_global(a: *const Basis, out: *mut Vector3) {
    let a = unsafe { a.read() };
    let value = a.get_scale_global(); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_is_finite(a: *const Basis) -> bool {
    let a = unsafe { a.read() };
    a.is_finite()
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_orthonormalize(a: *mut Basis) {
    unsafe { a.write(a.read().orthonormalized()) };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_orthogonalize(a: *mut Basis) {
    unsafe { a.write(a.read().orthogonalized()) };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_transpose(a: *mut Basis) {
    unsafe { a.write(a.read().transposed()) };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_invert(a: *mut Basis) {
    unsafe { a.write(a.read().inverse()) };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_scaled(a: *const Basis, s: *const Vector3, out: *mut Basis) {
    let a = unsafe { a.read() };
    let s = unsafe { s.read() };
    let value = a.scaled(s); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_scaled_local(a: *const Basis, s: *const Vector3, out: *mut Basis) {
    let a = unsafe { a.read() };
    let s = unsafe { s.read() };
    let value = a.scaled_local(s); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_scaled_orthogonal(a: *const Basis, s: *const Vector3, out: *mut Basis) {
    let a = unsafe { a.read() };
    let s = unsafe { s.read() };
    let value = a.scaled_orthogonal(s); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_scale(a: *mut Basis, s: *const Vector3) {
    let s = unsafe { s.read() };
    unsafe { a.write(a.read().scaled(s)) };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_scale_local(a: *mut Basis, s: *const Vector3) {
    let s = unsafe { s.read() };
    unsafe { a.write(a.read().scaled_local(s)) };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_scale_orthogonal(a: *mut Basis, s: *const Vector3) {
    let s = unsafe { s.read() };
    unsafe { a.write(a.read().scaled_orthogonal(s)) };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_is_same(a: *const Basis, b: *const Basis) -> bool {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    a.is_same(b)
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_is_equal_approx(a: *const Basis, b: *const Basis) -> bool {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    a.is_equal_approx(b)
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_from_scale(s: *const Vector3, out: *mut Basis) {
    let s = unsafe { s.read() };
    let value = Basis::from_scale(s); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_get_quaternion(a: *const Basis, out: *mut Quaternion) {
    let a = unsafe { a.read() };
    let value = a.get_quaternion(); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_set_quaternion(a: *mut Basis, q: *const Quaternion) {
    let q = unsafe { q.read() };
    unsafe { a.write(Basis::from_quaternion(q)) };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_set_axis_angle(a: *mut Basis, axis: *const Vector3, angle: Real) {
    let axis = unsafe { axis.read() };
    unsafe { a.write(Basis::from_axis_angle(axis,angle)) };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_get_euler(a: *const Basis, order: i32, out: *mut Vector3) {
    let a = unsafe { a.read() };
    let value = a.get_euler(order); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_set_euler(a: *mut Basis, e: *const Vector3, order: i32) {
    let e = unsafe { e.read() };
    unsafe { a.write(Basis::from_euler(e,order)) };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_lerp(a: *const Basis, b: *const Basis, t: Real, out: *mut Basis) {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    let value = a.lerp(b,t); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_diagonalize(a: *mut Basis, out: *mut Basis) {
    let value = {
        let mut m=unsafe {
            a.read()
        };
        let r=m.diagonalize();
        unsafe {
            a.write(m)
        };
        r
    };
    unsafe {
        out.write(value);
    }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_rotate_sh(a: *const Basis, values: *mut Real) {
    let a = unsafe { a.read() };
    {
        let mut v=unsafe {
            (values as *const [Real;9]).read()
        };
        a.rotate_sh(&mut v);
        unsafe {
            (values as *mut [Real;9]).write(v)
        };
    };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_get_axis_angle(a: *const Basis, axis: *mut Vector3, angle: *mut Real) {
    let a = unsafe { a.read() };
    {let (v,t)=a.get_axis_angle();unsafe {axis.write(v);angle.write(t);} };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_slerp(a: *const Basis, b: *const Basis, t: Real, out: *mut Basis) {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    let value = a.slerp(b,t); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_inverse(a: *const Basis, out: *mut Basis) {
    let a = unsafe { a.read() };
    let value = a.inverse(); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_get_rotation_quaternion(a: *const Basis, out: *mut Quaternion) {
    let a = unsafe { a.read() };
    let value = a.get_rotation_quaternion(); unsafe { out.write(value); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_looking_at(target:*const Vector3,up:*const Vector3,front:bool,out:*mut Basis)->bool{
    let target=unsafe {
        target.read()
    };
    let up=unsafe {
        up.read()
    };
    let (b,colinear)=Basis::looking_at(target,up,front);
    unsafe {
        out.write(b)
    };
    colinear
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_get_euler_normalized(a: *const Basis, order: i32, out: *mut Vector3) {
    let result = unsafe { a.read() }.get_euler_normalized(order);
    unsafe { out.write(result) };
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_get_rotation_axis_angle(a: *const Basis, axis: *mut Vector3, angle: *mut Real) {
    let (v, t) = unsafe { a.read() }.get_rotation_axis_angle();
    unsafe { axis.write(v); angle.write(t); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_get_rotation_axis_angle_local(a: *const Basis, axis: *mut Vector3, angle: *mut Real) {
    let (v, t) = unsafe { a.read() }.get_rotation_axis_angle_local();
    unsafe { axis.write(v); angle.write(t); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_basis_rotate_to_align(a: *mut Basis, start: *const Vector3, end: *const Vector3) {
    let (mut value, start, end) = unsafe { (a.read(), start.read(), end.read()) };
    value.rotate_to_align(start, end);
    unsafe { a.write(value) };
}
