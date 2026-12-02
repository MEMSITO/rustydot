//**************************************************************************
//  transform_3d.rs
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

//! C ABI adapter for the transform_3d module.

use super::*;

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform3d_inverse(a: *const Transform3D, out: *mut Transform3D) { *out=(*a).inverse(); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform3d_affine_inverse(a: *const Transform3D, out: *mut Transform3D) { *out=(*a).affine_inverse(); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform3d_orthonormalized(a: *const Transform3D, out: *mut Transform3D) { *out=(*a).orthonormalized(); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform3d_orthogonalized(a: *const Transform3D, out: *mut Transform3D) { *out=(*a).orthogonalized(); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform3d_rotated(a: *const Transform3D, axis: *const Vector3, angle: Real, out: *mut Transform3D) { *out=(*a).rotated(*axis,angle); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform3d_rotated_local(a: *const Transform3D, axis: *const Vector3, angle: Real, out: *mut Transform3D) { *out=(*a).rotated_local(*axis,angle); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform3d_rotated_basis(a: *const Transform3D, axis: *const Vector3, angle: Real, out: *mut Transform3D) { *out=(*a).rotated_basis(*axis,angle); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform3d_scaled(a: *const Transform3D, v: *const Vector3, out: *mut Transform3D) { *out=(*a).scaled(*v); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform3d_scaled_local(a: *const Transform3D, v: *const Vector3, out: *mut Transform3D) { *out=(*a).scaled_local(*v); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform3d_scaled_basis(a: *const Transform3D, v: *const Vector3, out: *mut Transform3D) { *out=(*a).scaled_basis(*v); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform3d_translated(a: *const Transform3D, v: *const Vector3, out: *mut Transform3D) { *out=(*a).translated(*v); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform3d_translated_local(a: *const Transform3D, v: *const Vector3, out: *mut Transform3D) { *out=(*a).translated_local(*v); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform3d_is_equal_approx(a: *const Transform3D, b: *const Transform3D) -> bool { (*a).is_equal_approx(*b) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform3d_is_same(a: *const Transform3D, b: *const Transform3D) -> bool { (*a).is_same(*b) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform3d_is_finite(a: *const Transform3D) -> bool { (*a).is_finite() }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform3d_mul(a: *const Transform3D, b: *const Transform3D, out: *mut Transform3D) { *out=(*a).mul(*b); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform3d_inverse_xform(a: *const Transform3D, b: *const Transform3D, out: *mut Transform3D) { *out=(*a).inverse_xform(*b); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform3d_interpolate_with(a: *const Transform3D, b: *const Transform3D, t: Real, out: *mut Transform3D) { *out=(*a).interpolate_with(*b,t); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform3d_xform_aabb(a: *const Transform3D, b: *const Aabb, out: *mut Aabb) { *out=(*a).xform_aabb(*b); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform3d_xform_inv_aabb(a: *const Transform3D, b: *const Aabb, out: *mut Aabb) { *out=(*a).xform_inv_aabb(*b); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform3d_xform_plane_fast(a: *const Transform3D, p: *const Plane, b: *const Basis, out: *mut Plane) { *out=(*a).xform_plane_fast(*p,*b); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform3d_xform_array(a: *const Transform3D, input: *const Vector3, out: *mut Vector3, len: usize, inverse: bool) { let a=*a; for i in 0..len { let p=*input.add(i); *out.add(i)=if inverse {a.xform_inv(p)} else {a.xform(p)}; } }
