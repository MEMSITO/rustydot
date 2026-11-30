/**************************************************************************/
/*  rect2i_binds.cpp                                                      */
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
#include "core/string/ustring.h"

#include <cstddef>
#include <type_traits>

static_assert(std::is_standard_layout_v<Rect2i>);
static_assert(std::is_trivially_copyable_v<Rect2i>);

static_assert(sizeof(Rect2i) == 4 * sizeof(int32_t), "Rect2i ABI mismatch with Rust");
static_assert(alignof(Rect2i) == alignof(int32_t), "Rect2i alignment mismatch");
static_assert(offsetof(Rect2i, position) == 0);
static_assert(offsetof(Rect2i, size) == sizeof(Vector2i));
static_assert(sizeof(int) == sizeof(int32_t));

bool Rect2i::intersects(const Rect2i &other) const {
#ifdef MATH_CHECKS
	if (unlikely(size.x < 0 || size.y < 0 || other.size.x < 0 || other.size.y < 0)) {
		ERR_PRINT("Rect2i size is negative, this is not supported. Use Rect2i.abs() to get a Rect2i with a positive size.");
	}
#endif
	return godot_rect2i_intersects(this, &other);
}

bool Rect2i::encloses(const Rect2i &other) const {
#ifdef MATH_CHECKS
	if (unlikely(size.x < 0 || size.y < 0 || other.size.x < 0 || other.size.y < 0)) {
		ERR_PRINT("Rect2i size is negative, this is not supported. Use Rect2i.abs() to get a Rect2i with a positive size.");
	}
#endif
	return godot_rect2i_encloses(this, &other);
}

Rect2i Rect2i::intersection(const Rect2i &other) const {
#ifdef MATH_CHECKS
	if (unlikely(size.x < 0 || size.y < 0 || other.size.x < 0 || other.size.y < 0)) {
		ERR_PRINT("Rect2i size is negative, this is not supported. Use Rect2i.abs() to get a Rect2i with a positive size.");
	}
#endif
	Rect2i out;
	godot_rect2i_intersection(this, &other, &out);
	return out;
}

Rect2i Rect2i::merge(const Rect2i &other) const {
#ifdef MATH_CHECKS
	if (unlikely(size.x < 0 || size.y < 0 || other.size.x < 0 || other.size.y < 0)) {
		ERR_PRINT("Rect2i size is negative, this is not supported. Use Rect2i.abs() to get a Rect2i with a positive size.");
	}
#endif
	Rect2i out;
	godot_rect2i_merge(this, &other, &out);
	return out;
}

bool Rect2i::has_point(const Vector2i &point) const {
#ifdef MATH_CHECKS
	if (unlikely(size.x < 0 || size.y < 0)) {
		ERR_PRINT("Rect2i size is negative, this is not supported. Use Rect2i.abs() to get a Rect2i with a positive size.");
	}
#endif
	return godot_rect2i_has_point(this, &point);
}

Rect2i Rect2i::grow_individual(int left, int top, int right, int bottom) const {
	Rect2i out;
	godot_rect2i_grow_individual(this, left, top, right, bottom, &out);
	return out;
}

void Rect2i::expand_to(const Vector2i &point) {
#ifdef MATH_CHECKS
	if (unlikely(size.x < 0 || size.y < 0)) {
		ERR_PRINT("Rect2i size is negative, this is not supported. Use Rect2i.abs() to get a Rect2i with a positive size.");
	}
#endif
	godot_rect2i_expand_to(this, &point);
}

Rect2i::operator String() const {
	return "[P: " + String(position) + ", S: " + String(size) + "]";
}

Rect2i::operator Rect2() const {
	return Rect2(position, size);
}
