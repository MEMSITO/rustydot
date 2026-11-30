/**************************************************************************/
/*  rect2_binds.cpp                                                       */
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

#include "core/math/rect2.h"
#include "core/math/rect2i.h"
#include "core/math/transform_2d.h"
#include "core/string/ustring.h"

#include <cstddef>
#include <type_traits>

static_assert(std::is_standard_layout_v<Rect2>);
static_assert(std::is_trivially_copyable_v<Rect2>);

static_assert(sizeof(Rect2) == 4 * sizeof(real_t), "Rect2 ABI mismatch with Rust");
static_assert(alignof(Rect2) == alignof(real_t), "Rect2 alignment mismatch");
static_assert(offsetof(Rect2, position) == 0);
static_assert(offsetof(Rect2, size) == sizeof(Vector2));
static_assert(sizeof(int) == sizeof(int32_t));

bool Rect2::intersects(const Rect2 &other, bool borders) const {
#ifdef MATH_CHECKS
	if (unlikely(size.x < 0 || size.y < 0 || other.size.x < 0 || other.size.y < 0)) {
		ERR_PRINT("Rect2 size is negative, this is not supported. Use Rect2.abs() to get a Rect2 with a positive size.");
	}
#endif
	return godot_rect2_intersects(this, &other, borders);
}

bool Rect2::encloses(const Rect2 &other) const {
#ifdef MATH_CHECKS
	if (unlikely(size.x < 0 || size.y < 0 || other.size.x < 0 || other.size.y < 0)) {
		ERR_PRINT("Rect2 size is negative, this is not supported. Use Rect2.abs() to get a Rect2 with a positive size.");
	}
#endif
	return godot_rect2_encloses(this, &other);
}

Rect2 Rect2::intersection(const Rect2 &other) const {
#ifdef MATH_CHECKS
	if (unlikely(size.x < 0 || size.y < 0 || other.size.x < 0 || other.size.y < 0)) {
		ERR_PRINT("Rect2 size is negative, this is not supported. Use Rect2.abs() to get a Rect2 with a positive size.");
	}
#endif
	Rect2 out;
	godot_rect2_intersection(this, &other, &out);
	return out;
}

Rect2 Rect2::merge(const Rect2 &other) const {
#ifdef MATH_CHECKS
	if (unlikely(size.x < 0 || size.y < 0 || other.size.x < 0 || other.size.y < 0)) {
		ERR_PRINT("Rect2 size is negative, this is not supported. Use Rect2.abs() to get a Rect2 with a positive size.");
	}
#endif
	Rect2 out;
	godot_rect2_merge(this, &other, &out);
	return out;
}

bool Rect2::has_point(const Vector2 &point) const {
#ifdef MATH_CHECKS
	if (unlikely(size.x < 0 || size.y < 0)) {
		ERR_PRINT("Rect2 size is negative, this is not supported. Use Rect2.abs() to get a Rect2 with a positive size.");
	}
#endif
	return godot_rect2_has_point(this, &point);
}

Rect2 Rect2::grow_individual(real_t left, real_t top, real_t right, real_t bottom) const {
	Rect2 out;
	godot_rect2_grow_individual(this, left, top, right, bottom, &out);
	return out;
}

void Rect2::expand_to(const Vector2 &point) {
#ifdef MATH_CHECKS
	if (unlikely(size.x < 0 || size.y < 0)) {
		ERR_PRINT("Rect2 size is negative, this is not supported. Use Rect2.abs() to get a Rect2 with a positive size.");
	}
#endif
	godot_rect2_expand_to(this, &point);
}

bool Rect2::is_equal_approx(const Rect2 &other) const {
	return godot_rect2_is_equal_approx(this, &other);
}

bool Rect2::is_same(const Rect2 &other) const {
	return godot_rect2_is_same(this, &other);
}

bool Rect2::is_finite() const {
	return godot_rect2_is_finite(this);
}

bool Rect2::intersects_transformed(const Transform2D &transform, const Rect2 &other) const {
#ifdef MATH_CHECKS
	if (unlikely(size.x < 0 || size.y < 0 || other.size.x < 0 || other.size.y < 0)) {
		ERR_PRINT("Rect2 size is negative, this is not supported. Use Rect2.abs() to get a Rect2 with a positive size.");
	}
#endif
	return godot_rect2_intersects_transformed(this, &transform, &other);
}

Rect2 Rect2::intersection_transformed(const Transform2D &transform, const Rect2 &other) const {
#ifdef MATH_CHECKS
	if (unlikely(size.x < 0 || size.y < 0 || other.size.x < 0 || other.size.y < 0)) {
		ERR_PRINT("Rect2 size is negative, this is not supported. Use Rect2.abs() to get a Rect2 with a positive size.");
	}
#endif
	Rect2 out;
	godot_rect2_intersection_transformed(this, &transform, &other, &out);
	return out;
}

bool Rect2::intersects_segment(const Point2 &from, const Point2 &to, Point2 *pos, Point2 *normal) const {
#ifdef MATH_CHECKS
	if (unlikely(size.x < 0 || size.y < 0)) {
		ERR_PRINT("Rect2 size is negative, this is not supported. Use Rect2.abs() to get a Rect2 with a positive size.");
	}
#endif
	return godot_rect2_intersects_segment(this, &from, &to, pos, normal);
}

bool Rect2::intersects_ray(const Point2 &from, const Vector2 &dir, Point2 *pos) const {
#ifdef MATH_CHECKS
	if (unlikely(size.x < 0 || size.y < 0)) {
		ERR_PRINT("Rect2 size is negative, this is not supported. Use Rect2.abs() to get a Rect2 with a positive size.");
	}
#endif
	return godot_rect2_intersects_ray(this, &from, &dir, pos);
}

real_t Rect2::distance_to(const Vector2 &point) const {
#ifdef MATH_CHECKS
	if (unlikely(size.x < 0 || size.y < 0)) {
		ERR_PRINT("Rect2 size is negative, this is not supported. Use Rect2.abs() to get a Rect2 with a positive size.");
	}
#endif
	return godot_rect2_distance_to(this, &point);
}

bool Rect2::intersects_filled_polygon(const Vector2 *points, int count) const {
	if (count > 0) {
		ERR_FAIL_NULL_V(points, false);
	}
	return godot_rect2_intersects_filled_polygon(this, points, count);
}

Rect2 Rect2::from_points(const Vector2 *points, int count) {
	Rect2 result;
	ERR_FAIL_NULL_V_MSG(points, result, "The pointer of points passed in is invalid.");
	ERR_FAIL_COND_V_MSG(count <= 0, result, "The number of points passed in is invalid.");
	godot_rect2_from_points(points, count, &result);
	return result;
}

Rect2::operator String() const {
	return "[P: " + position.operator String() + ", S: " + size.operator String() + "]";
}

Rect2::operator Rect2i() const {
	return Rect2i(position, size);
}
