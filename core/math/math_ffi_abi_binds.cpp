/**************************************************************************/
/*  math_ffi_abi_binds.cpp                                                */
/**************************************************************************/
/*                         This file is part of:                          */
/*                             RUSTYDOT ENGINE                            */
/*                        https://godotengine.org                         */
/**************************************************************************/
/* Copyright (c) 2026-present Rustydot Engine contributors                */
/*                                          (see RUSTYDOT_AUTHORS.md)     */
/* Copyright (c) 2014-present Godot Engine contributors (see AUTHORS.md). */
/* Copyright (c) 2007-2014 Juan Linietsky, Ariel Manzur.                  */
/*                                                                        */
/* Permission is hereby granted, free of charge, to any person obtaining  */
/* a copy of this software and associated documentation files (the        */
/* "Software"), to deal in the Software without restriction, including    */
/* without limitation the rights to use, copy, modify, merge, publish,    */
/* distribute, sublicense, and/or sell copies of the Software, and to     */
/* permit persons to whom the Software is furnished to do so, subject to  */
/* the following conditions:                                              */
/*                                                                        */
/* The above copyright notice and this permission notice shall be         */
/* included in all copies or substantial portions of the Software.        */
/*                                                                        */
/* THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,        */
/* EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF     */
/* MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. */
/* IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY   */
/* CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,   */
/* TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE      */
/* SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.                 */
/**************************************************************************/

#include "core/math/aabb.h"
#include "core/math/basis.h"
#include "core/math/color.h"
#include "core/math/face3.h"
#include "core/math/plane.h"
#include "core/math/projection.h"
#include "core/math/quaternion.h"
#include "core/math/rect2.h"
#include "core/math/rect2i.h"
#include "core/math/transform_2d.h"
#include "core/math/transform_3d.h"
#include "core/math/vector2.h"
#include "core/math/vector2i.h"
#include "core/math/vector3.h"
#include "core/math/vector3i.h"
#include "core/math/vector4.h"
#include "core/math/vector4i.h"

#include <cstddef>
#include <cstdint>

static_assert(sizeof(Vector2) == 2 * sizeof(real_t));
static_assert(alignof(Vector2) == alignof(real_t));
static_assert(offsetof(Vector2, x) == 0 * sizeof(real_t));
static_assert(offsetof(Vector2, y) == 1 * sizeof(real_t));
static_assert(sizeof(Vector3) == 3 * sizeof(real_t));
static_assert(alignof(Vector3) == alignof(real_t));
static_assert(offsetof(Vector3, x) == 0 * sizeof(real_t));
static_assert(offsetof(Vector3, y) == 1 * sizeof(real_t));
static_assert(offsetof(Vector3, z) == 2 * sizeof(real_t));
static_assert(sizeof(Vector4) == 4 * sizeof(real_t));
static_assert(alignof(Vector4) == alignof(real_t));
static_assert(offsetof(Vector4, x) == 0 * sizeof(real_t));
static_assert(offsetof(Vector4, y) == 1 * sizeof(real_t));
static_assert(offsetof(Vector4, z) == 2 * sizeof(real_t));
static_assert(offsetof(Vector4, w) == 3 * sizeof(real_t));
static_assert(sizeof(Vector2i) == 2 * sizeof(int32_t));
static_assert(alignof(Vector2i) == alignof(int32_t));
static_assert(offsetof(Vector2i, x) == 0 * sizeof(int32_t));
static_assert(offsetof(Vector2i, y) == 1 * sizeof(int32_t));
static_assert(sizeof(Vector3i) == 3 * sizeof(int32_t));
static_assert(alignof(Vector3i) == alignof(int32_t));
static_assert(offsetof(Vector3i, x) == 0 * sizeof(int32_t));
static_assert(offsetof(Vector3i, y) == 1 * sizeof(int32_t));
static_assert(offsetof(Vector3i, z) == 2 * sizeof(int32_t));
static_assert(sizeof(Vector4i) == 4 * sizeof(int32_t));
static_assert(alignof(Vector4i) == alignof(int32_t));
static_assert(offsetof(Vector4i, x) == 0 * sizeof(int32_t));
static_assert(offsetof(Vector4i, y) == 1 * sizeof(int32_t));
static_assert(offsetof(Vector4i, z) == 2 * sizeof(int32_t));
static_assert(offsetof(Vector4i, w) == 3 * sizeof(int32_t));
static_assert(sizeof(Quaternion) == 4 * sizeof(real_t));
static_assert(alignof(Quaternion) == alignof(real_t));
static_assert(offsetof(Quaternion, x) == 0 * sizeof(real_t));
static_assert(offsetof(Quaternion, y) == 1 * sizeof(real_t));
static_assert(offsetof(Quaternion, z) == 2 * sizeof(real_t));
static_assert(offsetof(Quaternion, w) == 3 * sizeof(real_t));
static_assert(sizeof(Color) == 4 * sizeof(float));
static_assert(alignof(Color) == alignof(float));
static_assert(offsetof(Color, r) == 0 * sizeof(float));
static_assert(offsetof(Color, g) == 1 * sizeof(float));
static_assert(offsetof(Color, b) == 2 * sizeof(float));
static_assert(offsetof(Color, a) == 3 * sizeof(float));
static_assert(sizeof(AABB) == 6 * sizeof(real_t));
static_assert(alignof(AABB) == alignof(real_t));
static_assert(offsetof(AABB, position) == 0 * sizeof(real_t));
static_assert(offsetof(AABB, size) == 3 * sizeof(real_t));
static_assert(sizeof(Rect2) == 4 * sizeof(real_t));
static_assert(alignof(Rect2) == alignof(real_t));
static_assert(offsetof(Rect2, position) == 0 * sizeof(real_t));
static_assert(offsetof(Rect2, size) == 2 * sizeof(real_t));
static_assert(sizeof(Rect2i) == 4 * sizeof(int32_t));
static_assert(alignof(Rect2i) == alignof(int32_t));
static_assert(offsetof(Rect2i, position) == 0 * sizeof(int32_t));
static_assert(offsetof(Rect2i, size) == 2 * sizeof(int32_t));
static_assert(sizeof(Plane) == 4 * sizeof(real_t));
static_assert(alignof(Plane) == alignof(real_t));
static_assert(offsetof(Plane, normal) == 0 * sizeof(real_t));
static_assert(offsetof(Plane, d) == 3 * sizeof(real_t));
static_assert(sizeof(Basis) == 9 * sizeof(real_t));
static_assert(alignof(Basis) == alignof(real_t));
static_assert(offsetof(Basis, rows) == 0 * sizeof(real_t));
static_assert(sizeof(Transform2D) == 6 * sizeof(real_t));
static_assert(alignof(Transform2D) == alignof(real_t));
static_assert(offsetof(Transform2D, columns) == 0 * sizeof(real_t));
static_assert(sizeof(Transform3D) == 12 * sizeof(real_t));
static_assert(alignof(Transform3D) == alignof(real_t));
static_assert(offsetof(Transform3D, basis) == 0 * sizeof(real_t));
static_assert(offsetof(Transform3D, origin) == 9 * sizeof(real_t));
static_assert(sizeof(Projection) == 16 * sizeof(real_t));
static_assert(alignof(Projection) == alignof(real_t));
static_assert(offsetof(Projection, columns) == 0 * sizeof(real_t));
static_assert(sizeof(Face3) == 9 * sizeof(real_t));
static_assert(alignof(Face3) == alignof(real_t));
static_assert(offsetof(Face3, vertex) == 0 * sizeof(real_t));
