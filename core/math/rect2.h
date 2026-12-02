/**************************************************************************/
/*  rect2.h                                                               */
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

#pragma once

#include "core/error/error_macros.h"
#include "core/math/vector2.h"
#include "core/templates/hashfuncs.h"

class String;
struct Rect2i;
struct Transform2D;

struct Rect2;

// C ABI implemented by the Rust rustydot_math crate.
extern "C" {
bool godot_rect2_intersects(const Rect2 *self, const Rect2 *other, bool borders);
bool godot_rect2_encloses(const Rect2 *self, const Rect2 *other);
void godot_rect2_intersection(const Rect2 *self, const Rect2 *other, Rect2 *out);
void godot_rect2_merge(const Rect2 *self, const Rect2 *other, Rect2 *out);
bool godot_rect2_has_point(const Rect2 *self, const Vector2 *point);
void godot_rect2_grow_individual(const Rect2 *self, real_t left, real_t top, real_t right, real_t bottom, Rect2 *out);
void godot_rect2_expand_to(Rect2 *self, const Vector2 *point);
bool godot_rect2_is_equal_approx(const Rect2 *self, const Rect2 *other);
bool godot_rect2_is_same(const Rect2 *self, const Rect2 *other);
bool godot_rect2_is_finite(const Rect2 *self);
bool godot_rect2_intersects_transformed(const Rect2 *self, const Transform2D *transform, const Rect2 *other);
void godot_rect2_intersection_transformed(const Rect2 *self, const Transform2D *transform, const Rect2 *other, Rect2 *out);
bool godot_rect2_intersects_segment(const Rect2 *self, const Vector2 *from, const Vector2 *to, Vector2 *pos, Vector2 *normal);
bool godot_rect2_intersects_ray(const Rect2 *self, const Vector2 *from, const Vector2 *dir, Vector2 *pos);
real_t godot_rect2_distance_to(const Rect2 *self, const Vector2 *point);
bool godot_rect2_intersects_filled_polygon(const Rect2 *self, const Vector2 *points, int count);
void godot_rect2_from_points(const Vector2 *points, int count, Rect2 *out);
}

struct [[nodiscard]] Rect2 {
	Point2 position;
	Size2 size;

	const Vector2 &get_position() const { return position; }
	void set_position(const Vector2 &p_pos) { position = p_pos; }
	const Vector2 &get_size() const { return size; }
	void set_size(const Vector2 &p_size) { size = p_size; }

	real_t get_area() const { return size.width * size.height; }

	_FORCE_INLINE_ Vector2 get_center() const { return position + (size * 0.5f); }

	bool intersects(const Rect2 &p_rect, bool p_include_borders = false) const;

	real_t distance_to(const Vector2 &p_point) const;

	bool intersects_transformed(const Transform2D &p_xform, const Rect2 &p_rect) const;

	bool intersects_segment(const Point2 &p_from, const Point2 &p_to, Point2 *r_pos = nullptr, Point2 *r_normal = nullptr) const;

	bool intersects_ray(const Point2 &p_from, const Vector2 &p_dir, Point2 *r_pos = nullptr) const;

	bool encloses(const Rect2 &p_rect) const;

	_FORCE_INLINE_ bool has_area() const {
		return size.x > 0.0f && size.y > 0.0f;
	}

	Rect2 intersection_transformed(const Transform2D &p_xform, const Rect2 &p_rect) const;

	// Returns the intersection between two Rect2s or an empty Rect2 if there is no intersection.
	Rect2 intersection(const Rect2 &p_rect) const;

	Rect2 merge(const Rect2 &p_rect) const;

	bool has_point(const Point2 &p_point) const;

	bool is_equal_approx(const Rect2 &p_rect) const;
	bool is_same(const Rect2 &p_rect) const;
	bool is_finite() const;

	constexpr bool operator==(const Rect2 &p_rect) const { return position == p_rect.position && size == p_rect.size; }
	constexpr bool operator!=(const Rect2 &p_rect) const { return position != p_rect.position || size != p_rect.size; }

	inline Rect2 grow(real_t p_amount) const {
		Rect2 g = *this;
		g.grow_by(p_amount);
		return g;
	}

	inline void grow_by(real_t p_amount) {
		position.x -= p_amount;
		position.y -= p_amount;
		size.width += p_amount * 2;
		size.height += p_amount * 2;
	}

	inline Rect2 grow_side(Side p_side, real_t p_amount) const {
		Rect2 g = *this;
		g = g.grow_individual((SIDE_LEFT == p_side) ? p_amount : 0,
				(SIDE_TOP == p_side) ? p_amount : 0,
				(SIDE_RIGHT == p_side) ? p_amount : 0,
				(SIDE_BOTTOM == p_side) ? p_amount : 0);
		return g;
	}

	inline Rect2 grow_side_bind(uint32_t p_side, real_t p_amount) const {
		return grow_side(Side(p_side), p_amount);
	}

	Rect2 grow_individual(real_t p_left, real_t p_top, real_t p_right, real_t p_bottom) const;

	_FORCE_INLINE_ Rect2 expand(const Vector2 &p_vector) const {
		Rect2 r = *this;
		r.expand_to(p_vector);
		return r;
	}

	void expand_to(const Vector2 &p_vector);

	_FORCE_INLINE_ Rect2 abs() const {
		return Rect2(position + size.minf(0), size.abs());
	}

	_FORCE_INLINE_ Rect2 round() const {
		return Rect2(position.round(), size.round());
	}

	Vector2 get_support(const Vector2 &p_direction) const {
		Vector2 support = position;
		if (p_direction.x > 0.0f) {
			support.x += size.x;
		}
		if (p_direction.y > 0.0f) {
			support.y += size.y;
		}
		return support;
	}

	bool intersects_filled_polygon(const Vector2 *p_points, int p_point_count) const;

	_FORCE_INLINE_ void set_end(const Vector2 &p_end) {
		size = p_end - position;
	}

	_FORCE_INLINE_ Vector2 get_end() const {
		return position + size;
	}

	explicit operator String() const;
	operator Rect2i() const;

	uint32_t hash() const {
		uint32_t h = hash_murmur3_one_real(position.x);
		h = hash_murmur3_one_real(position.y, h);
		h = hash_murmur3_one_real(size.x, h);
		h = hash_murmur3_one_real(size.y, h);
		return hash_fmix32(h);
	}

	static Rect2 from_points(const Vector2 *p_points, int p_point_count);

	Rect2() = default;
	constexpr Rect2(real_t p_x, real_t p_y, real_t p_width, real_t p_height) :
			position(Point2(p_x, p_y)),
			size(Size2(p_width, p_height)) {
	}
	constexpr Rect2(const Point2 &p_pos, const Size2 &p_size) :
			position(p_pos),
			size(p_size) {
	}
};

template <>
struct is_zero_constructible<Rect2> : std::true_type {};
