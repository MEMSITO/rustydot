/**************************************************************************/
/*  aabb.h                                                                */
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

#include "core/math/plane.h"
#include "core/math/vector3.h"
#include "core/templates/hashfuncs.h"

class Variant;
struct AABB;

extern "C" {
real_t godot_aabb_get_volume(const AABB *p_aabb);
bool godot_aabb_is_equal_approx(const AABB *p_a, const AABB *p_b);
bool godot_aabb_is_same(const AABB *p_a, const AABB *p_b);
bool godot_aabb_is_finite(const AABB *p_aabb);
bool godot_aabb_intersects(const AABB *p_a, const AABB *p_b);
bool godot_aabb_intersects_inclusive(const AABB *p_a, const AABB *p_b);
bool godot_aabb_encloses(const AABB *p_a, const AABB *p_b);
void godot_aabb_merge_with(AABB *p_aabb, const AABB *p_other);
void godot_aabb_intersection(const AABB *p_a, const AABB *p_b, AABB *r_result);
bool godot_aabb_smits_intersect_ray(const AABB *p_aabb, const Vector3 *p_from, const Vector3 *p_dir, real_t p_t0, real_t p_t1);
bool godot_aabb_find_intersects_ray(const AABB *p_aabb, const Vector3 *p_from, const Vector3 *p_dir, bool *r_inside, Vector3 *r_intersection_point, Vector3 *r_normal);
bool godot_aabb_intersects_segment(const AABB *p_aabb, const Vector3 *p_from, const Vector3 *p_to, Vector3 *r_intersection_point, Vector3 *r_normal);
bool godot_aabb_intersects_plane(const AABB *p_aabb, const Plane *p_plane);
bool godot_aabb_intersects_convex_shape(const AABB *p_aabb, const Plane *p_planes, int p_plane_count, const Vector3 *p_points, int p_point_count);
bool godot_aabb_inside_convex_shape(const AABB *p_aabb, const Plane *p_planes, int p_plane_count);
bool godot_aabb_has_point(const AABB *p_aabb, const Vector3 *p_point);
void godot_aabb_get_support(const AABB *p_aabb, const Vector3 *p_dir, Vector3 *r_result);
void godot_aabb_get_longest_axis(const AABB *p_aabb, Vector3 *r_result);
int godot_aabb_get_longest_axis_index(const AABB *p_aabb);
real_t godot_aabb_get_longest_axis_size(const AABB *p_aabb);
void godot_aabb_get_shortest_axis(const AABB *p_aabb, Vector3 *r_result);
int godot_aabb_get_shortest_axis_index(const AABB *p_aabb);
real_t godot_aabb_get_shortest_axis_size(const AABB *p_aabb);
void godot_aabb_grow_by(AABB *p_aabb, real_t p_amount);
bool godot_aabb_get_edge(const AABB *p_aabb, int p_edge, Vector3 *r_from, Vector3 *r_to);
bool godot_aabb_get_endpoint(const AABB *p_aabb, int p_point, Vector3 *r_endpoint);
void godot_aabb_expand_to(AABB *p_aabb, const Vector3 *p_vector);
void godot_aabb_project_range_in_plane(const AABB *p_aabb, const Plane *p_plane, real_t *r_min, real_t *r_max);
void godot_aabb_quantize(AABB *p_aabb, real_t p_unit);
}

struct [[nodiscard]] AABB {
	Vector3 position;
	Vector3 size;

	_FORCE_INLINE_ real_t get_volume() const { return godot_aabb_get_volume(this); }
	_FORCE_INLINE_ bool has_volume() const { return size.x > 0.0f && size.y > 0.0f && size.z > 0.0f; }
	_FORCE_INLINE_ bool has_surface() const { return size.x > 0.0f || size.y > 0.0f || size.z > 0.0f; }

	const Vector3 &get_position() const { return position; }
	void set_position(const Vector3 &p_pos) { position = p_pos; }
	const Vector3 &get_size() const { return size; }
	void set_size(const Vector3 &p_size) { size = p_size; }

	constexpr bool operator==(const AABB &p_rval) const {
		return position == p_rval.position && size == p_rval.size;
	}
	constexpr bool operator!=(const AABB &p_rval) const {
		return position != p_rval.position || size != p_rval.size;
	}

	_FORCE_INLINE_ bool is_equal_approx(const AABB &p_aabb) const { return godot_aabb_is_equal_approx(this, &p_aabb); }
	_FORCE_INLINE_ bool is_same(const AABB &p_aabb) const { return godot_aabb_is_same(this, &p_aabb); }
	_FORCE_INLINE_ bool is_finite() const { return godot_aabb_is_finite(this); }

	_FORCE_INLINE_ bool intersects(const AABB &p_aabb) const { return godot_aabb_intersects(this, &p_aabb); }
	_FORCE_INLINE_ bool intersects_inclusive(const AABB &p_aabb) const { return godot_aabb_intersects_inclusive(this, &p_aabb); }
	_FORCE_INLINE_ bool encloses(const AABB &p_aabb) const { return godot_aabb_encloses(this, &p_aabb); }

	_FORCE_INLINE_ void merge_with(const AABB &p_aabb) { godot_aabb_merge_with(this, &p_aabb); }
	_FORCE_INLINE_ AABB merge(const AABB &p_with) const {
		AABB aabb = *this;
		aabb.merge_with(p_with);
		return aabb;
	}
	_FORCE_INLINE_ AABB intersection(const AABB &p_aabb) const {
		AABB result;
		godot_aabb_intersection(this, &p_aabb, &result);
		return result;
	}
	_FORCE_INLINE_ bool smits_intersect_ray(const Vector3 &p_from, const Vector3 &p_dir, real_t p_t0, real_t p_t1) const {
		return godot_aabb_smits_intersect_ray(this, &p_from, &p_dir, p_t0, p_t1);
	}

	_FORCE_INLINE_ bool intersects_segment(const Vector3 &p_from, const Vector3 &p_to, Vector3 *r_intersection_point = nullptr, Vector3 *r_normal = nullptr) const {
		return godot_aabb_intersects_segment(this, &p_from, &p_to, r_intersection_point, r_normal);
	}
	_FORCE_INLINE_ bool intersects_ray(const Vector3 &p_from, const Vector3 &p_dir) const {
		bool inside;
		return find_intersects_ray(p_from, p_dir, inside);
	}
	_FORCE_INLINE_ bool find_intersects_ray(const Vector3 &p_from, const Vector3 &p_dir, bool &r_inside, Vector3 *r_intersection_point = nullptr, Vector3 *r_normal = nullptr) const {
		return godot_aabb_find_intersects_ray(this, &p_from, &p_dir, &r_inside, r_intersection_point, r_normal);
	}

	_FORCE_INLINE_ bool intersects_convex_shape(const Plane *p_planes, int p_plane_count, const Vector3 *p_points, int p_point_count) const {
		return godot_aabb_intersects_convex_shape(this, p_planes, p_plane_count, p_points, p_point_count);
	}
	_FORCE_INLINE_ bool inside_convex_shape(const Plane *p_planes, int p_plane_count) const {
		return godot_aabb_inside_convex_shape(this, p_planes, p_plane_count);
	}
	_FORCE_INLINE_ bool intersects_plane(const Plane &p_plane) const {
		return godot_aabb_intersects_plane(this, &p_plane);
	}

	_FORCE_INLINE_ bool has_point(const Vector3 &p_point) const { return godot_aabb_has_point(this, &p_point); }
	_FORCE_INLINE_ Vector3 get_support(const Vector3 &p_direction) const {
		Vector3 result;
		godot_aabb_get_support(this, &p_direction, &result);
		return result;
	}

	_FORCE_INLINE_ Vector3 get_longest_axis() const {
		Vector3 result;
		godot_aabb_get_longest_axis(this, &result);
		return result;
	}
	_FORCE_INLINE_ int get_longest_axis_index() const { return godot_aabb_get_longest_axis_index(this); }
	_FORCE_INLINE_ real_t get_longest_axis_size() const { return godot_aabb_get_longest_axis_size(this); }

	_FORCE_INLINE_ Vector3 get_shortest_axis() const {
		Vector3 result;
		godot_aabb_get_shortest_axis(this, &result);
		return result;
	}
	_FORCE_INLINE_ int get_shortest_axis_index() const { return godot_aabb_get_shortest_axis_index(this); }
	_FORCE_INLINE_ real_t get_shortest_axis_size() const { return godot_aabb_get_shortest_axis_size(this); }

	_FORCE_INLINE_ void grow_by(real_t p_amount) { godot_aabb_grow_by(this, p_amount); }
	_FORCE_INLINE_ AABB grow(real_t p_by) const {
		AABB aabb = *this;
		aabb.grow_by(p_by);
		return aabb;
	}

	_FORCE_INLINE_ void get_edge(int p_edge, Vector3 &r_from, Vector3 &r_to) const {
		ERR_FAIL_COND(!godot_aabb_get_edge(this, p_edge, &r_from, &r_to));
	}
	_FORCE_INLINE_ Vector3 get_endpoint(int p_point) const {
		Vector3 ep;
		ERR_FAIL_COND_V(!godot_aabb_get_endpoint(this, p_point, &ep), Vector3());
		return ep;
	}

	_FORCE_INLINE_ void expand_to(const Vector3 &p_vector) { godot_aabb_expand_to(this, &p_vector); }
	_FORCE_INLINE_ AABB expand(const Vector3 &p_vector) const {
		AABB aabb = *this;
		aabb.expand_to(p_vector);
		return aabb;
	}

	_FORCE_INLINE_ void project_range_in_plane(const Plane &p_plane, real_t &r_min, real_t &r_max) const {
		godot_aabb_project_range_in_plane(this, &p_plane, &r_min, &r_max);
	}

	_FORCE_INLINE_ AABB abs() const {
		return AABB(position + size.minf(0), size.abs());
	}

	Variant intersects_segment_bind(const Vector3 &p_from, const Vector3 &p_to) const;
	Variant intersects_ray_bind(const Vector3 &p_from, const Vector3 &p_dir) const;

	_FORCE_INLINE_ void quantize(real_t p_unit) { godot_aabb_quantize(this, p_unit); }
	_FORCE_INLINE_ AABB quantized(real_t p_unit) const {
		AABB ret = *this;
		ret.quantize(p_unit);
		return ret;
	}

	_FORCE_INLINE_ void set_end(const Vector3 &p_end) { size = p_end - position; }
	_FORCE_INLINE_ Vector3 get_end() const { return position + size; }
	_FORCE_INLINE_ Vector3 get_center() const { return position + (size * 0.5f); }

	uint32_t hash() const {
		uint32_t h = hash_murmur3_one_real(position.x);
		h = hash_murmur3_one_real(position.y, h);
		h = hash_murmur3_one_real(position.z, h);
		h = hash_murmur3_one_real(size.x, h);
		h = hash_murmur3_one_real(size.y, h);
		h = hash_murmur3_one_real(size.z, h);
		return hash_fmix32(h);
	}

	explicit operator String() const;

	AABB() = default;
	constexpr AABB(const Vector3 &p_pos, const Vector3 &p_size) :
			position(p_pos),
			size(p_size) {
	}
	constexpr AABB(real_t p_pos_x, real_t p_pos_y, real_t p_pos_z, real_t p_size_x, real_t p_size_y, real_t p_size_z) :
			position(p_pos_x, p_pos_y, p_pos_z),
			size(p_size_x, p_size_y, p_size_z) {
	}
};

static_assert(sizeof(AABB) == sizeof(Vector3) * 2, "AABB ABI mismatch with Rust");

template <>
struct is_zero_constructible<AABB> : std::true_type {};
