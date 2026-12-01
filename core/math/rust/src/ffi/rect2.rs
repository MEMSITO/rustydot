//**************************************************************************
//  rect2.rs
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

//! C ABI adapter for the rect2 module.

use super::*;

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_rect2_intersects(this: *const Rect2, other: *const Rect2, borders: bool) -> bool { let s = *this; let other = *other; s.intersects(other, borders) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_rect2_encloses(this: *const Rect2, other: *const Rect2) -> bool { let s = *this; let other = *other; s.encloses(other) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_rect2_intersection(this: *const Rect2, other: *const Rect2, out: *mut Rect2) { let s = *this; let other = *other; out.write(s.intersection(other)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_rect2_merge(this: *const Rect2, other: *const Rect2, out: *mut Rect2) { let s = *this; let other = *other; out.write(s.merge(other)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_rect2_has_point(this: *const Rect2, point: *const Vector2) -> bool { let s = *this; let point = *point; s.has_point(point) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_rect2_grow_individual(this: *const Rect2, left: Real, top: Real, right: Real, bottom: Real, out: *mut Rect2) { let s = *this; out.write(s.grow_individual(left, top, right, bottom)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_rect2_expand_to(this: *mut Rect2, point: *const Vector2) { let s = *this; let point = *point; this.write(s.expanded(point)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_rect2_is_equal_approx(this: *const Rect2, other: *const Rect2) -> bool { let s = *this; let other = *other; s.position.is_equal_approx(other.position) && s.size.is_equal_approx(other.size) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_rect2_is_same(this: *const Rect2, other: *const Rect2) -> bool { let s = *this; let other = *other; s.position.is_same(other.position) && s.size.is_same(other.size) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_rect2_is_finite(this: *const Rect2) -> bool { let s = *this; s.position.is_finite() && s.size.is_finite() }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_rect2_intersects_transformed(this: *const Rect2, transform: *const Transform2D, other: *const Rect2) -> bool { let s = *this; let transform = *transform; let other = *other; s.intersects_transformed(transform, other) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_rect2_intersection_transformed(this: *const Rect2, transform: *const Transform2D, other: *const Rect2, out: *mut Rect2) { let s = *this; let transform = *transform; let other = *other; out.write(s.intersection_transformed(transform, other)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_rect2_intersects_segment(this: *const Rect2, from: *const Vector2, to: *const Vector2, pos: *mut Vector2, normal: *mut Vector2) -> bool {
    if let Some((p,n)) = (*this).intersects_segment(*from,*to) { if !normal.is_null() { normal.write(n); } if !pos.is_null() { pos.write(p); } true } else { false }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_rect2_intersects_ray(this: *const Rect2, from: *const Vector2, dir: *const Vector2, pos: *mut Vector2) -> bool {
    if let Some(p) = (*this).intersects_ray(*from,*dir) { if !pos.is_null() { pos.write(p); } true } else { false }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_rect2_distance_to(this: *const Rect2, point: *const Vector2) -> Real { let s = *this; let point = *point; s.distance_to(point) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_rect2_intersects_filled_polygon(this: *const Rect2, points: *const Vector2, count: i32) -> bool {
    if count <= 0 { return true; }
    if points.is_null() || (count as usize) > (isize::MAX as usize)/std::mem::size_of::<Vector2>() {return false;}
    (*this).intersects_filled_polygon(std::slice::from_raw_parts(points,count as usize))
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_rect2_from_points(points: *const Vector2, count: i32, out: *mut Rect2) {
    if count <= 0 || points.is_null() || (count as usize) > (isize::MAX as usize)/std::mem::size_of::<Vector2>() {out.write(Rect2::default());return;}
    let value=Rect2::from_points(std::slice::from_raw_parts(points,count as usize)); out.write(value);
}
