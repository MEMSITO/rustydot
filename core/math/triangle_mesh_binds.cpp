/**************************************************************************/
/*  triangle_mesh_binds.cpp                                               */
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

#include "core/math/triangle_mesh.h"
#include "core/object/class_db.h"

#include <cstddef>

static_assert(sizeof(int) == sizeof(int32_t));
static_assert(offsetof(TriangleMesh::BVH, aabb) == 0);
static_assert(offsetof(TriangleMesh::BVH, center) == sizeof(AABB));
static_assert(offsetof(TriangleMesh::BVH, left) == sizeof(AABB) + sizeof(Vector3));
static_assert(offsetof(TriangleMesh::BVH, right) == offsetof(TriangleMesh::BVH, left) + sizeof(int32_t));
static_assert(offsetof(TriangleMesh::BVH, face_index) == offsetof(TriangleMesh::BVH, right) + sizeof(int32_t));
static_assert(sizeof(TriangleMesh::BVH) == (sizeof(AABB) + sizeof(Vector3) + 3 * sizeof(int32_t) + alignof(TriangleMesh::BVH) - 1) / alignof(TriangleMesh::BVH) * alignof(TriangleMesh::BVH));
static_assert(offsetof(TriangleMesh::Triangle, normal) == 0);
static_assert(offsetof(TriangleMesh::Triangle, indices) == sizeof(Vector3));
static_assert(offsetof(TriangleMesh::Triangle, surface_index) == sizeof(Vector3) + 3 * sizeof(int32_t));
static_assert(sizeof(TriangleMesh::Triangle) == sizeof(Vector3) + 4 * sizeof(int32_t));
extern "C" {
size_t godot_triangle_mesh_build_bvh(TriangleMesh::BVH *nodes, size_t count, size_t capacity, int32_t *depth);
bool godot_triangle_mesh_query(const TriangleMesh::BVH *nodes, size_t node_count, const TriangleMesh::Triangle *triangles, size_t triangle_count, const Vector3 *vertices, size_t vertex_count, const Vector3 *from, const Vector3 *other, bool segment, Vector3 *point, Vector3 *normal, int32_t *surface, int32_t *face);
bool godot_triangle_mesh_query_convex(const TriangleMesh::BVH *nodes, size_t node_count, const TriangleMesh::Triangle *triangles, size_t triangle_count, const Vector3 *vertices, size_t vertex_count, const Plane *planes, size_t plane_count, const Vector3 *points, size_t point_count, const Transform3D *scale);
}

void TriangleMesh::get_indices(Vector<int> *r_triangles_indices) const {
	if (!valid) {
		return;
	}

	const int triangles_num = triangles.size();

	// Parse vertices indices
	const Triangle *triangles_read = triangles.ptr();

	r_triangles_indices->resize(triangles_num * 3);
	int *r_indices_write = r_triangles_indices->ptrw();

	for (int i = 0; i < triangles_num; ++i) {
		r_indices_write[3 * i + 0] = triangles_read[i].indices[0];
		r_indices_write[3 * i + 1] = triangles_read[i].indices[1];
		r_indices_write[3 * i + 2] = triangles_read[i].indices[2];
	}
}

void TriangleMesh::create(const Vector<Vector3> &p_faces, const Vector<int32_t> &p_surface_indices) {
	valid = false;

	ERR_FAIL_COND(p_surface_indices.size() && p_surface_indices.size() != p_faces.size());

	int fc = p_faces.size();
	ERR_FAIL_COND(!fc || ((fc % 3) != 0));
	fc /= 3;
	triangles.resize(fc);

	bvh.resize(fc * 3); //will never be larger than this (todo make better)
	BVH *bw = bvh.ptrw();

	{
		//create faces and indices and base bvh
		//except for the Set for repeated triangles, everything
		//goes in-place.

		const Vector3 *r = p_faces.ptr();
		const int32_t *si = p_surface_indices.ptr();
		Triangle *w = triangles.ptrw();
		HashMap<Vector3, int> db;

		for (int i = 0; i < fc; i++) {
			Triangle &f = w[i];
			const Vector3 *v = &r[i * 3];

			for (int j = 0; j < 3; j++) {
				int vidx = -1;
				Vector3 vs = v[j].snappedf(0.0001);
				HashMap<Vector3, int>::Iterator E = db.find(vs);
				if (E) {
					vidx = E->value;
				} else {
					vidx = db.size();
					db[vs] = vidx;
				}

				f.indices[j] = vidx;
				if (j == 0) {
					bw[i].aabb.position = vs;
				} else {
					bw[i].aabb.expand_to(vs);
				}
			}

			f.normal = Face3(r[i * 3 + 0], r[i * 3 + 1], r[i * 3 + 2]).get_plane().get_normal();
			f.surface_index = si ? si[i] : 0;

			bw[i].left = -1;
			bw[i].right = -1;
			bw[i].face_index = i;
			bw[i].center = bw[i].aabb.get_center();
		}

		vertices.resize(db.size());
		Vector3 *vw = vertices.ptrw();
		for (const KeyValue<Vector3, int> &E : db) {
			vw[E.value] = E.key;
		}
	}

	int32_t depth = 0;
	const size_t max_alloc = godot_triangle_mesh_build_bvh(bw, size_t(fc), size_t(bvh.size()), &depth);
	ERR_FAIL_COND(max_alloc == 0);
	max_depth = depth;
	bvh.resize(max_alloc);

	valid = true;
}

bool TriangleMesh::intersect_segment(const Vector3 &p_begin, const Vector3 &p_end, Vector3 &r_point, Vector3 &r_normal, int32_t *r_surf_index, int32_t *r_face_index) const {
	if (!valid) {
		return false;
	}
	return godot_triangle_mesh_query(bvh.ptr(), bvh.size(), triangles.ptr(), triangles.size(), vertices.ptr(), vertices.size(), &p_begin, &p_end, true, &r_point, &r_normal, r_surf_index, r_face_index);
}

bool TriangleMesh::intersect_ray(const Vector3 &p_begin, const Vector3 &p_dir, Vector3 &r_point, Vector3 &r_normal, int32_t *r_surf_index, int32_t *r_face_index) const {
	if (!valid) {
		return false;
	}
	return godot_triangle_mesh_query(bvh.ptr(), bvh.size(), triangles.ptr(), triangles.size(), vertices.ptr(), vertices.size(), &p_begin, &p_dir, false, &r_point, &r_normal, r_surf_index, r_face_index);
}

bool TriangleMesh::inside_convex_shape(const Plane *p_planes, int p_plane_count, const Vector3 *p_points, int p_point_count, Vector3 p_scale) const {
	if (!valid) {
		return false;
	}
	ERR_FAIL_COND_V(p_plane_count < 0 || p_point_count < 0, false);
	Transform3D scale(Basis().scaled(p_scale));
	return godot_triangle_mesh_query_convex(bvh.ptr(), bvh.size(), triangles.ptr(), triangles.size(), vertices.ptr(), vertices.size(), p_planes, size_t(p_plane_count), p_points, size_t(p_point_count), &scale);
}

bool TriangleMesh::is_valid() const {
	return valid;
}

Vector<Face3> TriangleMesh::get_faces() const {
	if (!valid) {
		return Vector<Face3>();
	}

	Vector<Face3> faces;
	int ts = triangles.size();
	faces.resize(triangles.size());

	Face3 *w = faces.ptrw();
	const Triangle *r = triangles.ptr();
	const Vector3 *rv = vertices.ptr();

	for (int i = 0; i < ts; i++) {
		for (int j = 0; j < 3; j++) {
			w[i].vertex[j] = rv[r[i].indices[j]];
		}
	}

	return faces;
}

AABB TriangleMesh::get_aabb() const {
	if (!valid) {
		return AABB();
	}

	return bvh[bvh.size() - 1].aabb;
}

bool TriangleMesh::create_from_faces(const Vector<Vector3> &p_faces) {
	create(p_faces);
	return is_valid();
}

Dictionary TriangleMesh::intersect_segment_scriptwrap(const Vector3 &p_begin, const Vector3 &p_end) const {
	if (!valid) {
		return Dictionary();
	}

	Vector3 r_point;
	Vector3 r_normal;
	int32_t r_face_index = -1;

	bool intersected = intersect_segment(p_begin, p_end, r_point, r_normal, nullptr, &r_face_index);
	if (!intersected) {
		return Dictionary();
	}

	Dictionary result;
	result["position"] = r_point;
	result["normal"] = r_normal;
	result["face_index"] = r_face_index;

	return result;
}

Dictionary TriangleMesh::intersect_ray_scriptwrap(const Vector3 &p_begin, const Vector3 &p_dir) const {
	if (!valid) {
		return Dictionary();
	}

	Vector3 r_point;
	Vector3 r_normal;
	int32_t r_face_index = -1;

	bool intersected = intersect_ray(p_begin, p_dir, r_point, r_normal, nullptr, &r_face_index);
	if (!intersected) {
		return Dictionary();
	}

	Dictionary result;
	result["position"] = r_point;
	result["normal"] = r_normal;
	result["face_index"] = r_face_index;

	return result;
}

Vector<Vector3> TriangleMesh::get_faces_scriptwrap() const {
	if (!valid) {
		return Vector<Vector3>();
	}

	Vector<Vector3> faces;
	int ts = triangles.size();
	faces.resize(triangles.size() * 3);

	Vector3 *w = faces.ptrw();
	const Triangle *r = triangles.ptr();
	const Vector3 *rv = vertices.ptr();

	for (int i = 0; i < ts; i++) {
		for (int j = 0; j < 3; j++) {
			w[i * 3 + j] = rv[r[i].indices[j]];
		}
	}

	return faces;
}

void TriangleMesh::_bind_methods() {
	ClassDB::bind_method(D_METHOD("create_from_faces", "faces"), &TriangleMesh::create_from_faces);
	ClassDB::bind_method(D_METHOD("get_faces"), &TriangleMesh::get_faces_scriptwrap);

	ClassDB::bind_method(D_METHOD("intersect_segment", "begin", "end"), &TriangleMesh::intersect_segment_scriptwrap);
	ClassDB::bind_method(D_METHOD("intersect_ray", "begin", "dir"), &TriangleMesh::intersect_ray_scriptwrap);
}

TriangleMesh::TriangleMesh() {
	valid = false;
	max_depth = 0;
}
