//**************************************************************************
//  lib.rs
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

pub mod math_defs;
pub use math_defs::Real;
#[path = "geometry/aabb.rs"]
pub mod aabb;
#[path = "geometry/plane.rs"]
pub mod plane;
#[path = "geometry/triangulate.rs"]
pub mod triangulate;
#[path = "vector/vector2.rs"]
pub mod vector2;
#[path = "vector/vector2i.rs"]
pub mod vector2i;
#[path = "vector/vector3.rs"]
pub mod vector3;
#[path = "vector/vector3i.rs"]
pub mod vector3i;
#[path = "vector/vector4.rs"]
pub mod vector4;
#[path = "vector/vector4i.rs"]
pub mod vector4i;
pub mod math_funcs;
#[path = "random/random_pcg.rs"]
pub mod random_pcg;
#[path = "geometry/face3.rs"]
pub mod face3;
#[path = "geometry/geometry_2d.rs"]
pub mod geometry_2d;
#[path = "geometry/geometry_3d.rs"]
pub mod geometry_3d;
#[path = "geometry/rect2.rs"]
pub mod rect2;
#[path = "geometry/rect2i.rs"]
pub mod rect2i;
#[path = "matrix/transform_2d.rs"]
pub mod transform_2d;
#[path = "matrix/quaternion.rs"]
pub mod quaternion;
#[path = "matrix/basis.rs"]
pub mod basis;
#[path = "spatial/a_star.rs"]
pub mod a_star;
#[path = "spatial/a_star_grid_2d.rs"]
pub mod a_star_grid_2d;
#[path = "matrix/transform_3d.rs"]
pub mod transform_3d;
#[path = "color/color.rs"]
pub mod color;
#[path = "geometry/convex_hull.rs"]
pub mod convex_hull;
#[path = "spatial/dynamic_bvh.rs"]
pub mod dynamic_bvh;
pub mod expression;
#[path = "geometry/quick_hull.rs"]
pub mod quick_hull;
#[path = "random/random_number_generator.rs"]
pub mod random_number_generator;
#[path = "matrix/transform_interpolator.rs"]
pub mod transform_interpolator;
#[path = "geometry/triangle_mesh.rs"]
pub mod triangle_mesh;
pub mod math_fieldwise;
#[path = "matrix/projection.rs"]
pub mod projection;

pub mod ffi;

#[path = "geometry/disjoint_set.rs"]
pub mod disjoint_set;
#[path = "geometry/delaunay_2d.rs"]
pub mod delaunay_2d;

#[path = "geometry/delaunay_3d.rs"]
pub mod delaunay_3d;

#[path = "spatial/bvh.rs"]
pub mod bvh;

// All engine Rust code shares one staticlib (and one Rust runtime).
#[path = "../../../os/rust/mod.rs"]
mod os;
#[path = "../../../input/rust/mod.rs"]
mod input;
#[path = "../../../string/rust/mod.rs"]
mod string;
#[path = "../../../io/rust/mod.rs"]
mod io;
#[path = "../../../profiling/rust/mod.rs"]
mod profiling;
#[path = "../../../extension/rust/mod.rs"]
mod extension;
