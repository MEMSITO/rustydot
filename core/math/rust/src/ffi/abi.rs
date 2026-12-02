//**************************************************************************
//  abi.rs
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

use core::mem::{align_of, size_of, offset_of};
use crate::Real;
use crate::vector2::Vector2;
use crate::vector3::Vector3;
use crate::vector4::Vector4;
use crate::vector2i::Vector2i;
use crate::vector3i::Vector3i;
use crate::vector4i::Vector4i;
use crate::quaternion::Quaternion;
use crate::color::Color;
use crate::aabb::Aabb;
use crate::rect2::Rect2;
use crate::rect2i::Rect2i;
use crate::plane::Plane;
use crate::basis::Basis;
use crate::transform_2d::Transform2D;
use crate::transform_3d::Transform3D;
use crate::projection::Projection;
use crate::face3::Face3;

const _: () = {
    assert!(size_of::<Vector2>() == 2 * size_of::<Real>());
    assert!(align_of::<Vector2>() == align_of::<Real>());
    assert!(offset_of!(Vector2, x) == 0 * size_of::<Real>());
    assert!(offset_of!(Vector2, y) == 1 * size_of::<Real>());
    assert!(size_of::<Vector3>() == 3 * size_of::<Real>());
    assert!(align_of::<Vector3>() == align_of::<Real>());
    assert!(offset_of!(Vector3, x) == 0 * size_of::<Real>());
    assert!(offset_of!(Vector3, y) == 1 * size_of::<Real>());
    assert!(offset_of!(Vector3, z) == 2 * size_of::<Real>());
    assert!(size_of::<Vector4>() == 4 * size_of::<Real>());
    assert!(align_of::<Vector4>() == align_of::<Real>());
    assert!(offset_of!(Vector4, x) == 0 * size_of::<Real>());
    assert!(offset_of!(Vector4, y) == 1 * size_of::<Real>());
    assert!(offset_of!(Vector4, z) == 2 * size_of::<Real>());
    assert!(offset_of!(Vector4, w) == 3 * size_of::<Real>());
    assert!(size_of::<Vector2i>() == 2 * size_of::<i32>());
    assert!(align_of::<Vector2i>() == align_of::<i32>());
    assert!(offset_of!(Vector2i, x) == 0 * size_of::<i32>());
    assert!(offset_of!(Vector2i, y) == 1 * size_of::<i32>());
    assert!(size_of::<Vector3i>() == 3 * size_of::<i32>());
    assert!(align_of::<Vector3i>() == align_of::<i32>());
    assert!(offset_of!(Vector3i, x) == 0 * size_of::<i32>());
    assert!(offset_of!(Vector3i, y) == 1 * size_of::<i32>());
    assert!(offset_of!(Vector3i, z) == 2 * size_of::<i32>());
    assert!(size_of::<Vector4i>() == 4 * size_of::<i32>());
    assert!(align_of::<Vector4i>() == align_of::<i32>());
    assert!(offset_of!(Vector4i, x) == 0 * size_of::<i32>());
    assert!(offset_of!(Vector4i, y) == 1 * size_of::<i32>());
    assert!(offset_of!(Vector4i, z) == 2 * size_of::<i32>());
    assert!(offset_of!(Vector4i, w) == 3 * size_of::<i32>());
    assert!(size_of::<Quaternion>() == 4 * size_of::<Real>());
    assert!(align_of::<Quaternion>() == align_of::<Real>());
    assert!(offset_of!(Quaternion, x) == 0 * size_of::<Real>());
    assert!(offset_of!(Quaternion, y) == 1 * size_of::<Real>());
    assert!(offset_of!(Quaternion, z) == 2 * size_of::<Real>());
    assert!(offset_of!(Quaternion, w) == 3 * size_of::<Real>());
    assert!(size_of::<Color>() == 4 * size_of::<f32>());
    assert!(align_of::<Color>() == align_of::<f32>());
    assert!(offset_of!(Color, r) == 0 * size_of::<f32>());
    assert!(offset_of!(Color, g) == 1 * size_of::<f32>());
    assert!(offset_of!(Color, b) == 2 * size_of::<f32>());
    assert!(offset_of!(Color, a) == 3 * size_of::<f32>());
    assert!(size_of::<Aabb>() == 6 * size_of::<Real>());
    assert!(align_of::<Aabb>() == align_of::<Real>());
    assert!(offset_of!(Aabb, position) == 0 * size_of::<Real>());
    assert!(offset_of!(Aabb, size) == 3 * size_of::<Real>());
    assert!(size_of::<Rect2>() == 4 * size_of::<Real>());
    assert!(align_of::<Rect2>() == align_of::<Real>());
    assert!(offset_of!(Rect2, position) == 0 * size_of::<Real>());
    assert!(offset_of!(Rect2, size) == 2 * size_of::<Real>());
    assert!(size_of::<Rect2i>() == 4 * size_of::<i32>());
    assert!(align_of::<Rect2i>() == align_of::<i32>());
    assert!(offset_of!(Rect2i, position) == 0 * size_of::<i32>());
    assert!(offset_of!(Rect2i, size) == 2 * size_of::<i32>());
    assert!(size_of::<Plane>() == 4 * size_of::<Real>());
    assert!(align_of::<Plane>() == align_of::<Real>());
    assert!(offset_of!(Plane, normal) == 0 * size_of::<Real>());
    assert!(offset_of!(Plane, d) == 3 * size_of::<Real>());
    assert!(size_of::<Basis>() == 9 * size_of::<Real>());
    assert!(align_of::<Basis>() == align_of::<Real>());
    assert!(offset_of!(Basis, rows) == 0 * size_of::<Real>());
    assert!(size_of::<Transform2D>() == 6 * size_of::<Real>());
    assert!(align_of::<Transform2D>() == align_of::<Real>());
    assert!(offset_of!(Transform2D, columns) == 0 * size_of::<Real>());
    assert!(size_of::<Transform3D>() == 12 * size_of::<Real>());
    assert!(align_of::<Transform3D>() == align_of::<Real>());
    assert!(offset_of!(Transform3D, basis) == 0 * size_of::<Real>());
    assert!(offset_of!(Transform3D, origin) == 9 * size_of::<Real>());
    assert!(size_of::<Projection>() == 16 * size_of::<Real>());
    assert!(align_of::<Projection>() == align_of::<Real>());
    assert!(offset_of!(Projection, columns) == 0 * size_of::<Real>());
    assert!(size_of::<Face3>() == 9 * size_of::<Real>());
    assert!(align_of::<Face3>() == align_of::<Real>());
    assert!(offset_of!(Face3, vertex) == 0 * size_of::<Real>());
    assert!(size_of::<crate::random_pcg::RandomPcg>() == 32);
};
