/**************************************************************************/
/*  geometry_3d.h                                                         */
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

#include "core/math/color.h"
#include "core/math/delaunay_3d.h"
#include "core/math/face3.h"
#include "core/math/vector2.h"
#include "core/templates/local_vector.h"
#include "core/templates/vector.h"

#include <cstddef>
#include <cstdint>

// C ABI implemented by rustydot_math. Required inputs are borrowed; outputs stay caller-owned.
extern "C" {
size_t godot_geometry_3d_clip_polygon(const Vector3 *points, size_t len, const Plane *plane, real_t epsilon, Vector3 *out, size_t capacity);
void godot_geometry_3d_generate_edf(const bool *voxels, size_t len, int32_t x, int32_t y, int32_t z, bool negative, uint32_t *out);
void godot_geometry_3d_generate_sdf8(const uint32_t *positive, const uint32_t *negative, size_t len, int8_t *out);
void godot_geometry_3d_get_closest_point_to_segment(const Vector3 *p_point, const Vector3 *p_segment_a, const Vector3 *p_segment_b, Vector3 *out);
void godot_geometry_3d_get_closest_point_to_segment_uncapped(const Vector3 *p_point, const Vector3 *p_segment_a, const Vector3 *p_segment_b, Vector3 *out);
bool godot_geometry_3d_ray_intersects_triangle(const Vector3 *p_from, const Vector3 *p_dir, const Vector3 *p_v0, const Vector3 *p_v1, const Vector3 *p_v2, Vector3 *r_res);
bool godot_geometry_3d_segment_intersects_triangle(const Vector3 *p_from, const Vector3 *p_to, const Vector3 *p_v0, const Vector3 *p_v1, const Vector3 *p_v2, Vector3 *r_res);
bool godot_geometry_3d_segment_intersects_sphere(const Vector3 *p_from, const Vector3 *p_to, const Vector3 *p_sphere_pos, real_t p_sphere_radius, Vector3 *r_res, Vector3 *r_norm);
bool godot_geometry_3d_point_in_projected_triangle(const Vector3 *p_point, const Vector3 *p_v1, const Vector3 *p_v2, const Vector3 *p_v3);
void godot_geometry_3d_triangle_get_barycentric_coords(const Vector3 *p_a, const Vector3 *p_b, const Vector3 *p_c, const Vector3 *p_pos, Vector3 *out);
void godot_geometry_3d_get_closest_points_between_segments(const Vector3 *p_p0, const Vector3 *p_p1, const Vector3 *p_q0, const Vector3 *p_q1, Vector3 *r_ps, Vector3 *r_qt);
bool godot_geometry_3d_segment_intersects_cylinder(const Vector3 *p_from, const Vector3 *p_to, real_t p_height, real_t p_radius, Vector3 *r_res, Vector3 *r_norm, int32_t p_cylinder_axis);
bool godot_geometry_3d_segment_intersects_convex(const Vector3 *p_from, const Vector3 *p_to, const Plane *p_planes, int32_t p_plane_count, Vector3 *r_res, Vector3 *r_norm);
bool godot_geometry_3d_triangle_sphere_intersection_test(const Vector3 *p_triangle_a, const Vector3 *p_triangle_b, const Vector3 *p_triangle_c, const Vector3 *p_normal, const Vector3 *p_sphere_pos, real_t p_sphere_radius, Vector3 *r_triangle_contact, Vector3 *r_sphere_contact);
}

namespace Geometry3D {
void get_closest_points_between_segments(const Vector3 &p_p0, const Vector3 &p_p1, const Vector3 &p_q0, const Vector3 &p_q1, Vector3 &r_ps, Vector3 &r_qt);
real_t get_closest_distance_between_segments(const Vector3 &p_p0, const Vector3 &p_p1, const Vector3 &p_q0, const Vector3 &p_q1);

inline bool ray_intersects_triangle(const Vector3 &p_from, const Vector3 &p_dir, const Vector3 &p_v0, const Vector3 &p_v1, const Vector3 &p_v2, Vector3 *r_res = nullptr) {
	return godot_geometry_3d_ray_intersects_triangle(&p_from, &p_dir, &p_v0, &p_v1, &p_v2, r_res);
}

inline bool segment_intersects_triangle(const Vector3 &p_from, const Vector3 &p_to, const Vector3 &p_v0, const Vector3 &p_v1, const Vector3 &p_v2, Vector3 *r_res = nullptr) {
	return godot_geometry_3d_segment_intersects_triangle(&p_from, &p_to, &p_v0, &p_v1, &p_v2, r_res);
}

inline bool segment_intersects_sphere(const Vector3 &p_from, const Vector3 &p_to, const Vector3 &p_sphere_pos, real_t p_sphere_radius, Vector3 *r_res = nullptr, Vector3 *r_norm = nullptr) {
	return godot_geometry_3d_segment_intersects_sphere(&p_from, &p_to, &p_sphere_pos, p_sphere_radius, r_res, r_norm);
}

inline bool segment_intersects_cylinder(const Vector3 &p_from, const Vector3 &p_to, real_t p_height, real_t p_radius, Vector3 *r_res = nullptr, Vector3 *r_norm = nullptr, int p_cylinder_axis = 2) {
	return godot_geometry_3d_segment_intersects_cylinder(&p_from, &p_to, p_height, p_radius, r_res, r_norm, p_cylinder_axis);
}

inline bool segment_intersects_convex(const Vector3 &p_from, const Vector3 &p_to, const Plane *p_planes, int p_plane_count, Vector3 *r_res, Vector3 *r_norm) {
	return godot_geometry_3d_segment_intersects_convex(&p_from, &p_to, p_planes, p_plane_count, r_res, r_norm);
}

inline Vector3 get_closest_point_to_segment(const Vector3 &p_point, const Vector3 &p_segment_a, const Vector3 &p_segment_b) {
	Vector3 out;
	godot_geometry_3d_get_closest_point_to_segment(&p_point, &p_segment_a, &p_segment_b, &out);
	return out;
}

#ifndef DISABLE_DEPRECATED
inline Vector3 get_closest_point_to_segment(const Vector3 &p_point, const Vector3 *p_segment) {
	return get_closest_point_to_segment(p_point, p_segment[0], p_segment[1]);
}
#endif // DISABLE_DEPRECATED

inline Vector3 get_closest_point_to_segment_uncapped(const Vector3 &p_point, const Vector3 &p_segment_a, const Vector3 &p_segment_b) {
	Vector3 out;
	godot_geometry_3d_get_closest_point_to_segment_uncapped(&p_point, &p_segment_a, &p_segment_b, &out);
	return out;
}

#ifndef DISABLE_DEPRECATED
inline Vector3 get_closest_point_to_segment_uncapped(const Vector3 &p_point, const Vector3 *p_segment) {
	return get_closest_point_to_segment_uncapped(p_point, p_segment[0], p_segment[1]);
}
#endif // DISABLE_DEPRECATED

inline bool point_in_projected_triangle(const Vector3 &p_point, const Vector3 &p_v1, const Vector3 &p_v2, const Vector3 &p_v3) {
	return godot_geometry_3d_point_in_projected_triangle(&p_point, &p_v1, &p_v2, &p_v3);
}

inline bool triangle_sphere_intersection_test(const Vector3 &p_triangle_a, const Vector3 &p_triangle_b, const Vector3 &p_triangle_c, const Vector3 &p_normal, const Vector3 &p_sphere_pos, real_t p_sphere_radius, Vector3 &r_triangle_contact, Vector3 &r_sphere_contact) {
	return godot_geometry_3d_triangle_sphere_intersection_test(&p_triangle_a, &p_triangle_b, &p_triangle_c, &p_normal, &p_sphere_pos, p_sphere_radius, &r_triangle_contact, &r_sphere_contact);
}

#ifndef DISABLE_DEPRECATED
inline bool triangle_sphere_intersection_test(const Vector3 *p_triangle, const Vector3 &p_normal, const Vector3 &p_sphere_pos, real_t p_sphere_radius, Vector3 &r_triangle_contact, Vector3 &r_sphere_contact) {
	return triangle_sphere_intersection_test(p_triangle[0], p_triangle[1], p_triangle[2], p_normal, p_sphere_pos, p_sphere_radius, r_triangle_contact, r_sphere_contact);
}
#endif // DISABLE_DEPRECATED

inline Vector<Vector3> clip_polygon(const Vector<Vector3> &p_polygon, const Plane &p_plane) {
	if (p_polygon.is_empty()) {
		return p_polygon;
	}
	Vector<Vector3> clipped;
	ERR_FAIL_COND_V(p_polygon.size() > INT32_MAX / 2, clipped);
	if (clipped.resize(p_polygon.size() * 2) != OK) {
		return Vector<Vector3>();
	}
	const size_t count = godot_geometry_3d_clip_polygon(p_polygon.ptr(), p_polygon.size(), &p_plane, (real_t)CMP_POINT_IN_PLANE_EPSILON, clipped.ptrw(), clipped.size());
	clipped.resize(count);
	return clipped;
}

inline Vector<int32_t> tetrahedralize_delaunay(const Vector<Vector3> &p_points) {
	Vector<Delaunay3D::OutputSimplex> tetr = Delaunay3D::tetrahedralize(p_points);
	Vector<int32_t> tetrahedrons;

	tetrahedrons.resize(4 * tetr.size());
	int32_t *ptr = tetrahedrons.ptrw();
	for (int i = 0; i < tetr.size(); i++) {
		*ptr++ = tetr[i].points[0];
		*ptr++ = tetr[i].points[1];
		*ptr++ = tetr[i].points[2];
		*ptr++ = tetr[i].points[3];
	}
	return tetrahedrons;
}

// Create a "wrap" that encloses the given geometry.
Vector<Face3> wrap_geometry(const Vector<Face3> &p_array, real_t *p_error = nullptr);

struct MeshData {
	struct Face {
		Plane plane;
		LocalVector<int> indices;
	};

	LocalVector<Face> faces;

	struct Edge {
		int vertex_a, vertex_b;
		int face_a, face_b;
	};

	LocalVector<Edge> edges;

	LocalVector<Vector3> vertices;

	void optimize_vertices();
};

MeshData build_convex_mesh(const Vector<Plane> &p_planes);
Vector<Plane> build_sphere_planes(real_t p_radius, int p_lats, int p_lons, Vector3::Axis p_axis = Vector3::AXIS_Z);
Vector<Plane> build_box_planes(const Vector3 &p_extents);
Vector<Plane> build_cylinder_planes(real_t p_radius, real_t p_height, int p_sides, Vector3::Axis p_axis = Vector3::AXIS_Z);
Vector<Plane> build_capsule_planes(real_t p_radius, real_t p_height, int p_sides, int p_lats, Vector3::Axis p_axis = Vector3::AXIS_Z);

Vector<Vector3> compute_convex_mesh_points(const Plane *p_planes, int p_plane_count);

#define FINDMINMAX(x0, x1, x2, min, max) \
	min = max = x0; \
	if (x1 < min) { \
		min = x1; \
	} \
	if (x1 > max) { \
		max = x1; \
	} \
	if (x2 < min) { \
		min = x2; \
	} \
	if (x2 > max) { \
		max = x2; \
	}

_FORCE_INLINE_ bool planeBoxOverlap(Vector3 p_normal, real_t p_d, Vector3 p_maxbox) {
	int q;
	Vector3 vmin, vmax;
	for (q = 0; q <= 2; q++) {
		if (p_normal[q] > 0.0f) {
			vmin[q] = -p_maxbox[q];
			vmax[q] = p_maxbox[q];
		} else {
			vmin[q] = p_maxbox[q];
			vmax[q] = -p_maxbox[q];
		}
	}
	if (p_normal.dot(vmin) + p_d > 0.0f) {
		return false;
	}
	if (p_normal.dot(vmax) + p_d >= 0.0f) {
		return true;
	}

	return false;
}

/*======================== X-tests ========================*/
#define AXISTEST_X01(a, b, fa, fb) \
	p0 = a * v0.y - b * v0.z; \
	p2 = a * v2.y - b * v2.z; \
	if (p0 < p2) { \
		min = p0; \
		max = p2; \
	} else { \
		min = p2; \
		max = p0; \
	} \
	rad = fa * p_box_half_size.y + fb * p_box_half_size.z; \
	if (min > rad || max < -rad) { \
		return false; \
	}

#define AXISTEST_X2(a, b, fa, fb) \
	p0 = a * v0.y - b * v0.z; \
	p1 = a * v1.y - b * v1.z; \
	if (p0 < p1) { \
		min = p0; \
		max = p1; \
	} else { \
		min = p1; \
		max = p0; \
	} \
	rad = fa * p_box_half_size.y + fb * p_box_half_size.z; \
	if (min > rad || max < -rad) { \
		return false; \
	}

/*======================== Y-tests ========================*/
#define AXISTEST_Y02(a, b, fa, fb) \
	p0 = -a * v0.x + b * v0.z; \
	p2 = -a * v2.x + b * v2.z; \
	if (p0 < p2) { \
		min = p0; \
		max = p2; \
	} else { \
		min = p2; \
		max = p0; \
	} \
	rad = fa * p_box_half_size.x + fb * p_box_half_size.z; \
	if (min > rad || max < -rad) { \
		return false; \
	}

#define AXISTEST_Y1(a, b, fa, fb) \
	p0 = -a * v0.x + b * v0.z; \
	p1 = -a * v1.x + b * v1.z; \
	if (p0 < p1) { \
		min = p0; \
		max = p1; \
	} else { \
		min = p1; \
		max = p0; \
	} \
	rad = fa * p_box_half_size.x + fb * p_box_half_size.z; \
	if (min > rad || max < -rad) { \
		return false; \
	}

/*======================== Z-tests ========================*/
#define AXISTEST_Z12(a, b, fa, fb) \
	p1 = a * v1.x - b * v1.y; \
	p2 = a * v2.x - b * v2.y; \
	if (p2 < p1) { \
		min = p2; \
		max = p1; \
	} else { \
		min = p1; \
		max = p2; \
	} \
	rad = fa * p_box_half_size.x + fb * p_box_half_size.y; \
	if (min > rad || max < -rad) { \
		return false; \
	}

#define AXISTEST_Z0(a, b, fa, fb) \
	p0 = a * v0.x - b * v0.y; \
	p1 = a * v1.x - b * v1.y; \
	if (p0 < p1) { \
		min = p0; \
		max = p1; \
	} else { \
		min = p1; \
		max = p0; \
	} \
	rad = fa * p_box_half_size.x + fb * p_box_half_size.y; \
	if (min > rad || max < -rad) { \
		return false; \
	}

_FORCE_INLINE_ bool triangle_box_overlap(const Vector3 &p_box_center, const Vector3 p_box_half_size, const Vector3 *p_triverts) {
	/*    use separating axis theorem to test overlap between triangle and box */
	/*    need to test for overlap in these directions: */
	/*    1) the {x,y,z}-directions (actually, since we use the AABB of the triangle */
	/*       we do not even need to test these) */
	/*    2) normal of the triangle */
	/*    3) crossproduct(edge from tri, {x,y,z}-directin) */
	/*       this gives 3x3=9 more tests */
	real_t min, max, p0, p1, p2, rad, fex, fey, fez;

	/* This is the fastest branch on Sun */
	/* move everything so that the boxcenter is in (0,0,0) */

	const Vector3 v0 = p_triverts[0] - p_box_center;
	const Vector3 v1 = p_triverts[1] - p_box_center;
	const Vector3 v2 = p_triverts[2] - p_box_center;

	/* compute triangle edges */
	const Vector3 e0 = v1 - v0; /* tri edge 0 */
	const Vector3 e1 = v2 - v1; /* tri edge 1 */
	const Vector3 e2 = v0 - v2; /* tri edge 2 */

	/* Bullet 3:  */
	/*  test the 9 tests first (this was faster) */
	fex = Math::abs(e0.x);
	fey = Math::abs(e0.y);
	fez = Math::abs(e0.z);
	AXISTEST_X01(e0.z, e0.y, fez, fey);
	AXISTEST_Y02(e0.z, e0.x, fez, fex);
	AXISTEST_Z12(e0.y, e0.x, fey, fex);

	fex = Math::abs(e1.x);
	fey = Math::abs(e1.y);
	fez = Math::abs(e1.z);
	AXISTEST_X01(e1.z, e1.y, fez, fey);
	AXISTEST_Y02(e1.z, e1.x, fez, fex);
	AXISTEST_Z0(e1.y, e1.x, fey, fex);

	fex = Math::abs(e2.x);
	fey = Math::abs(e2.y);
	fez = Math::abs(e2.z);
	AXISTEST_X2(e2.z, e2.y, fez, fey);
	AXISTEST_Y1(e2.z, e2.x, fez, fex);
	AXISTEST_Z12(e2.y, e2.x, fey, fex);

	/* Bullet 1: */
	/*  first test overlap in the {x,y,z}-directions */
	/*  find min, max of the triangle each direction, and test for overlap in */
	/*  that direction -- this is equivalent to testing a minimal AABB around */
	/*  the triangle against the AABB */

	/* test in X-direction */
	FINDMINMAX(v0.x, v1.x, v2.x, min, max);
	if (min > p_box_half_size.x || max < -p_box_half_size.x) {
		return false;
	}

	/* test in Y-direction */
	FINDMINMAX(v0.y, v1.y, v2.y, min, max);
	if (min > p_box_half_size.y || max < -p_box_half_size.y) {
		return false;
	}

	/* test in Z-direction */
	FINDMINMAX(v0.z, v1.z, v2.z, min, max);
	if (min > p_box_half_size.z || max < -p_box_half_size.z) {
		return false;
	}

	/* Bullet 2: */
	/*  test if the box intersects the plane of the triangle */
	/*  compute plane equation of triangle: normal*x+d=0 */
	const Vector3 normal = e0.cross(e1);
	const real_t d = -normal.dot(v0); /* plane eq: normal.x+d=0 */
	return planeBoxOverlap(normal, d, p_box_half_size); /* if true, box and triangle overlaps */
}

Vector<uint32_t> generate_edf(const Vector<bool> &p_voxels, const Vector3i &p_size, bool p_negative);
Vector<int8_t> generate_sdf8(const Vector<uint32_t> &p_positive, const Vector<uint32_t> &p_negative);

inline Vector3 triangle_get_barycentric_coords(const Vector3 &p_a, const Vector3 &p_b, const Vector3 &p_c, const Vector3 &p_pos) {
	Vector3 out;
	godot_geometry_3d_triangle_get_barycentric_coords(&p_a, &p_b, &p_c, &p_pos, &out);
	return out;
}

inline Color tetrahedron_get_barycentric_coords(const Vector3 &p_a, const Vector3 &p_b, const Vector3 &p_c, const Vector3 &p_d, const Vector3 &p_pos) {
	const Vector3 vap = p_pos - p_a;
	const Vector3 vbp = p_pos - p_b;

	const Vector3 vab = p_b - p_a;
	const Vector3 vac = p_c - p_a;
	const Vector3 vad = p_d - p_a;

	const Vector3 vbc = p_c - p_b;
	const Vector3 vbd = p_d - p_b;
	// ScTP computes the scalar triple product
#define STP(m_a, m_b, m_c) ((m_a).dot((m_b).cross((m_c))))
	const real_t va6 = STP(vbp, vbd, vbc);
	const real_t vb6 = STP(vap, vac, vad);
	const real_t vc6 = STP(vap, vad, vab);
	const real_t vd6 = STP(vap, vab, vac);
	const real_t v6 = 1 / STP(vab, vac, vad);
	return Color(va6 * v6, vb6 * v6, vc6 * v6, vd6 * v6);
#undef STP
}

_FORCE_INLINE_ Vector3 octahedron_map_decode(const Vector2 &p_uv) {
	// https://twitter.com/Stubbesaurus/status/937994790553227264
	const Vector2 f = p_uv * 2.0f - Vector2(1.0f, 1.0f);
	Vector3 n = Vector3(f.x, f.y, 1.0f - Math::abs(f.x) - Math::abs(f.y));
	const real_t t = CLAMP(-n.z, 0.0f, 1.0f);
	n.x += n.x >= 0 ? -t : t;
	n.y += n.y >= 0 ? -t : t;
	return n.normalized();
}
} //namespace Geometry3D
