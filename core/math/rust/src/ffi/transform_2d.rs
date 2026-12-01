//**************************************************************************
//  transform_2d.rs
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

//! C ABI adapter for the transform_2d module.

use super::*;

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_invert(this: *mut Transform2D) { let s = *this; this.write(s.inverse()); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_affine_invert(this: *mut Transform2D) { let s = *this; this.write(s.affine_inverse()); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_orthonormalize(this: *mut Transform2D) { let s = *this; this.write(s.orthonormalized()); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_inverse(this: *const Transform2D, out: *mut Transform2D) { let s = *this; out.write(s.inverse()); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_orthonormalized(this: *const Transform2D, out: *mut Transform2D) { let s = *this; out.write(s.orthonormalized()); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_get_skew(this: *const Transform2D) -> Real { let s = *this; s.get_skew() }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_get_rotation(this: *const Transform2D) -> Real { let s = *this; s.get_rotation() }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_determinant(this: *const Transform2D) -> Real { let s = *this; s.determinant() }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_is_conformal(this: *const Transform2D) -> bool { let s = *this; s.is_conformal() }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_is_finite(this: *const Transform2D) -> bool { let s = *this; s.is_finite() }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_is_equal_approx(this: *const Transform2D, other: *const Transform2D) -> bool { let s = *this; let other = *other; s.is_equal_approx(other) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_is_same(this: *const Transform2D, other: *const Transform2D) -> bool { let s = *this; let other = *other; s.is_same(other) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_get_scale(this: *const Transform2D, out: *mut Vector2) { let s = *this; out.write(s.get_scale()); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_set_rotation(this: *mut Transform2D, angle: Real) { let s = *this; this.write(s.with_rotation(angle)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_set_skew(this: *mut Transform2D, angle: Real) { let s = *this; this.write(s.with_skew(angle)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_rotate(this: *mut Transform2D, angle: Real) { let s = *this; this.write(s.rotated(angle)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_set_scale(this: *mut Transform2D, value: *const Vector2) { let s = *this; let value = *value; this.write(s.with_scale(value)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_scale(this: *mut Transform2D, value: *const Vector2) { let s = *this; let value = *value; this.write(s.scaled(value)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_scale_basis(this: *mut Transform2D, value: *const Vector2) { let s = *this; let value = *value; this.write(s.scaled_basis(value)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_translate_local(this: *mut Transform2D, value: *const Vector2) { let s = *this; let value = *value; this.write(s.translated_local(value)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_scaled(this: *const Transform2D, value: *const Vector2, out: *mut Transform2D) { let s = *this; let value = *value; out.write(s.scaled(value)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_scaled_local(this: *const Transform2D, value: *const Vector2, out: *mut Transform2D) { let s = *this; let value = *value; out.write(s.scaled_local(value)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_translated(this: *const Transform2D, value: *const Vector2, out: *mut Transform2D) { let s = *this; let value = *value; out.write(s.translated(value)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_translated_local(this: *const Transform2D, value: *const Vector2, out: *mut Transform2D) { let s = *this; let value = *value; out.write(s.translated_local(value)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_looking_at(this: *const Transform2D, value: *const Vector2, out: *mut Transform2D) { let s = *this; let value = *value; out.write(s.looking_at(value)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_rotated(this: *const Transform2D, angle: Real, out: *mut Transform2D) { let s = *this; out.write(s.rotated(angle)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_rotated_local(this: *const Transform2D, angle: Real, out: *mut Transform2D) { let s = *this; out.write(s.rotated_local(angle)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_untranslated(this: *const Transform2D, out: *mut Transform2D) { let s = *this; out.write(s.untranslated()); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_multiply(this: *const Transform2D, other: *const Transform2D, out: *mut Transform2D) { let s = *this; let other = *other; out.write(s.multiplied(other)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_interpolate_with(this: *const Transform2D, other: *const Transform2D, weight: Real, out: *mut Transform2D) { let s = *this; let other = *other; out.write(s.interpolate_with(other, weight)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_from_rotation(rotation: Real, position: *const Vector2, out: *mut Transform2D) { let position = *position; out.write(Transform2D::from_rotation(rotation,position)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_from_components(rotation: Real, scale: *const Vector2, skew: Real, position: *const Vector2, out: *mut Transform2D) { let scale = *scale; let position = *position; out.write(Transform2D::from_components(rotation,scale,skew,position)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_xform_rect(this: *const Transform2D, rect: *const Rect2, out: *mut Rect2) { let s = *this; let rect = *rect; out.write(s.xform_rect(rect)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_xform_array(this: *const Transform2D, points: *const Vector2, count: usize, out: *mut Vector2) {
    if count == 0 {return;}
    if points.is_null() || out.is_null() || count > (isize::MAX as usize)/std::mem::size_of::<Vector2>() {return;}
    let t=*this;
    for i in 0..count { let p=points.add(i).read(); out.add(i).write(t.xform(p)); }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_xform_rect_inv(this: *const Transform2D, rect: *const Rect2, out: *mut Rect2) { let s = *this; let rect = *rect; out.write(s.xform_rect_inv(rect)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_xform_inv_array(this: *const Transform2D, points: *const Vector2, count: usize, out: *mut Vector2) {
    if count == 0 {return;}
    if points.is_null() || out.is_null() || count > (isize::MAX as usize)/std::mem::size_of::<Vector2>() {return;}
    let t=*this;
    for i in 0..count { let p=points.add(i).read(); out.add(i).write(t.xform_inv(p)); }
}
