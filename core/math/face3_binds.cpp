/**************************************************************************/
/*  face3_binds.cpp                                                       */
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

#include "core/math/face3.h"
#include "core/math/geometry_3d.h"

int Face3::split_by_plane(const Plane &p_plane, Face3 p_res[3], bool p_is_point_over[3]) const {
	ERR_FAIL_COND_V(is_degenerate(), 0);
	return godot_face3_split_by_plane(this, &p_plane, p_res, p_is_point_over);
}

bool Face3::intersects_ray(const Vector3 &p_from, const Vector3 &p_dir, Vector3 *p_intersection) const {
	return Geometry3D::ray_intersects_triangle(p_from, p_dir, vertex[0], vertex[1], vertex[2], p_intersection);
}

bool Face3::intersects_segment(const Vector3 &p_from, const Vector3 &p_dir, Vector3 *p_intersection) const {
	return Geometry3D::segment_intersects_triangle(p_from, p_dir, vertex[0], vertex[1], vertex[2], p_intersection);
}

bool Face3::is_degenerate() const {
	return godot_face3_is_degenerate(this);
}

Vector3 Face3::get_random_point_inside() const {
	// Preserve the global Godot RNG and the original sequence of calls.
	real_t a = Math::random(0.0, 1.0);
	real_t b = Math::random(0.0, 1.0);
	Vector3 out;
	godot_face3_random_point(this, a, b, &out);
	return out;
}

Plane Face3::get_plane(ClockDirection p_dir) const {
	Plane out;
	godot_face3_get_plane(this, static_cast<int32_t>(p_dir), &out);
	return out;
}

real_t Face3::get_area() const {
	return godot_face3_get_area(this);
}

bool Face3::intersects_aabb(const AABB &p_aabb) const {
	return godot_face3_intersects_aabb(this, &p_aabb);
}

Face3::operator String() const {
	return String() + String(vertex[0]) + ", " + String(vertex[1]) + ", " + String(vertex[2]);
}

void Face3::project_range(const Vector3 &p_normal, const Transform3D &p_transform, real_t &r_min, real_t &r_max) const {
	Face3 transformed(p_transform.xform(vertex[0]), p_transform.xform(vertex[1]), p_transform.xform(vertex[2]));
	godot_face3_project_range(&transformed, &p_normal, &r_min, &r_max);
}

void Face3::get_support(const Vector3 &p_normal, const Transform3D &p_transform, Vector3 *p_vertices, int *p_count, int p_max) const {
	if (p_max <= 0) {
		return;
	}
	const Vector3 local_normal = p_transform.basis.xform_inv(p_normal);
	int32_t indices[3];
	*p_count = godot_face3_get_support(this, &local_normal, indices, p_max);
	for (int i = 0; i < *p_count; i++) {
		p_vertices[i] = p_transform.xform(vertex[indices[i]]);
	}
}

Vector3 Face3::get_closest_point_to(const Vector3 &p_point) const {
	Vector3 out;
	godot_face3_get_closest_point_to(this, &p_point, &out);
	return out;
}
