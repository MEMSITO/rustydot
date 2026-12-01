//**************************************************************************
//  mod.rs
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

//! C ABI exports. Core types remain available at their historical module paths.

pub use crate::a_star::ffi as a_star;
pub use crate::a_star_grid_2d::ffi as a_star_grid_2d;
pub use crate::aabb::ffi as aabb;
pub use crate::basis::ffi as basis;
pub use crate::color::ffi as color;
pub use crate::convex_hull::ffi as convex_hull;
pub use crate::dynamic_bvh::ffi as dynamic_bvh;
pub use crate::expression::ffi as expression;
pub use crate::face3::ffi as face3;
pub use crate::geometry_2d::ffi as geometry_2d;
pub use crate::geometry_3d::ffi as geometry_3d;
pub use crate::math_fieldwise::ffi as math_fieldwise;
pub use crate::math_funcs::ffi as math_funcs;
pub use crate::plane::ffi as plane;
pub use crate::projection::ffi as projection;
pub use crate::quaternion::ffi as quaternion;
pub use crate::quick_hull::ffi as quick_hull;
pub use crate::random_number_generator::ffi as random_number_generator;
pub use crate::random_pcg::ffi as random_pcg;
pub use crate::rect2::ffi as rect2;
pub use crate::rect2i::ffi as rect2i;
pub use crate::transform_2d::ffi as transform_2d;
pub use crate::transform_3d::ffi as transform_3d;
pub use crate::transform_interpolator::ffi as transform_interpolator;
pub use crate::triangle_mesh::ffi as triangle_mesh;
pub use crate::triangulate::ffi as triangulate;
pub use crate::vector2::ffi as vector2;
pub use crate::vector2i::ffi as vector2i;
pub use crate::vector3::ffi as vector3;
pub use crate::vector3i::ffi as vector3i;
pub use crate::vector4::ffi as vector4;
pub use crate::vector4i::ffi as vector4i;

mod abi;

pub use crate::disjoint_set::ffi as disjoint_set;
pub use crate::delaunay_2d::ffi as delaunay_2d;

pub use crate::delaunay_3d::ffi as delaunay_3d;

pub use crate::bvh::ffi as bvh;
