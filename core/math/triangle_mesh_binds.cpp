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
#include "core/templates/sort_array.h"

static_assert(sizeof(int) == sizeof(int32_t));
extern "C" {
// Return 0=skip, 1=branch, 2=hit, -1=invalid/fail. Child indices are returned separately.
using RustMeshVisit = int32_t (*)(void *, int32_t, int32_t *, int32_t *, Vector3 *, int32_t *);
using RustMeshAccept = void (*)(void *, int32_t, const Vector3 *);
bool godot_triangle_mesh_trace(void *context, int32_t root, int32_t count, const Vector3 *direction, real_t limit, RustMeshVisit visit, RustMeshAccept accept);
bool godot_triangle_mesh_contains(void *context, int32_t root, int32_t count, RustMeshVisit visit);
}

int TriangleMesh::_create_bvh(BVH *p_bvh, BVH **p_bb, int p_from, int p_size, int p_depth, int &r_max_depth, int &r_max_alloc) {
	if (p_depth > r_max_depth) {
		r_max_depth = p_depth;
	}

	if (p_size == 1) {
		return p_bb[p_from] - p_bvh;
	} else if (p_size == 0) {
		return -1;
	}

	AABB aabb;
	aabb = p_bb[p_from]->aabb;
	for (int i = 1; i < p_size; i++) {
		aabb.merge_with(p_bb[p_from + i]->aabb);
	}

	int li = aabb.get_longest_axis_index();

	switch (li) {
		case Vector3::AXIS_X: {
			SortArray<BVH *, BVHCmpX> sort_x;
			sort_x.nth_element(0, p_size, p_size / 2, &p_bb[p_from]);
			//sort_x.sort(&p_bb[p_from],p_size);
		} break;
		case Vector3::AXIS_Y: {
			SortArray<BVH *, BVHCmpY> sort_y;
			sort_y.nth_element(0, p_size, p_size / 2, &p_bb[p_from]);
			//sort_y.sort(&p_bb[p_from],p_size);
		} break;
		case Vector3::AXIS_Z: {
			SortArray<BVH *, BVHCmpZ> sort_z;
			sort_z.nth_element(0, p_size, p_size / 2, &p_bb[p_from]);
			//sort_z.sort(&p_bb[p_from],p_size);

		} break;
	}

	int left = _create_bvh(p_bvh, p_bb, p_from, p_size / 2, p_depth + 1, r_max_depth, r_max_alloc);
	int right = _create_bvh(p_bvh, p_bb, p_from + p_size / 2, p_size - p_size / 2, p_depth + 1, r_max_depth, r_max_alloc);

	int index = r_max_alloc++;
	BVH *_new = &p_bvh[index];
	_new->aabb = aabb;
	_new->center = aabb.get_center();
	_new->face_index = -1;
	_new->left = left;
	_new->right = right;

	return index;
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

	Vector<BVH *> bwptrs;
	bwptrs.resize(fc);
	BVH **bwp = bwptrs.ptrw();
	for (int i = 0; i < fc; i++) {
		bwp[i] = &bw[i];
	}

	max_depth = 0;
	int max_alloc = fc;
	_create_bvh(bw, bwp, 0, fc, 1, max_depth, max_alloc);

	bvh.resize(max_alloc); //resize back

	valid = true;
}

bool TriangleMesh::intersect_segment(const Vector3 &p_begin, const Vector3 &p_end, Vector3 &r_point, Vector3 &r_normal, int32_t *r_surf_index, int32_t *r_face_index) const {
	if (!valid) {
		return false;
	}
	Vector3 direction = (p_end - p_begin).normalized();
	struct Context {
		const BVH *nodes;
		const Triangle *triangles;
		const Vector3 *vertices;
		const Vector3 *begin;
		const Vector3 *other;
		Vector3 *point;
		Vector3 *normal;
		int32_t *surface;
		int32_t *face;
	};
	Context ctx{ bvh.ptr(), triangles.ptr(), vertices.ptr(), &p_begin, &p_end, &r_point, &r_normal, r_surf_index, r_face_index };
	const bool hit = godot_triangle_mesh_trace(&ctx, bvh.size() - 1, bvh.size(), &direction, 1e10, [](void *opaque, int32_t node, int32_t *left, int32_t *right, Vector3 *point, int32_t *face) -> int32_t {
				const auto &context = *static_cast<Context *>(opaque);
				const BVH &b = context.nodes[node];
				if (!b.aabb.intersects_segment(*context.begin, *context.other)) { return 0; }
				if (b.face_index < 0) { *left = b.left; *right = b.right; return 1; }
				const Triangle &tri = context.triangles[b.face_index];
				Face3 f3(context.vertices[tri.indices[0]], context.vertices[tri.indices[1]], context.vertices[tri.indices[2]]);
				if (!f3.intersects_segment(*context.begin, *context.other, point)) { return 0; }
				*face = b.face_index;
				return 2; }, [](void *opaque, int32_t face, const Vector3 *point) {
				auto &context = *static_cast<Context *>(opaque);
				const Triangle &tri = context.triangles[face];
				Face3 f3(context.vertices[tri.indices[0]], context.vertices[tri.indices[1]], context.vertices[tri.indices[2]]);
				*context.point = *point;
				*context.normal = f3.get_plane().get_normal();
				if (context.surface) { *context.surface = tri.surface_index; }
				if (context.face) { *context.face = face; } });
	if (hit && direction.dot(r_normal) > 0) {
		r_normal = -r_normal;
	}
	return hit;
}

bool TriangleMesh::intersect_ray(const Vector3 &p_begin, const Vector3 &p_dir, Vector3 &r_point, Vector3 &r_normal, int32_t *r_surf_index, int32_t *r_face_index) const {
	if (!valid) {
		return false;
	}
	Vector3 direction = p_dir;
	struct Context {
		const BVH *nodes;
		const Triangle *triangles;
		const Vector3 *vertices;
		const Vector3 *begin;
		const Vector3 *other;
		Vector3 *point;
		Vector3 *normal;
		int32_t *surface;
		int32_t *face;
	};
	Context ctx{ bvh.ptr(), triangles.ptr(), vertices.ptr(), &p_begin, &p_dir, &r_point, &r_normal, r_surf_index, r_face_index };
	const bool hit = godot_triangle_mesh_trace(&ctx, bvh.size() - 1, bvh.size(), &direction, 1e20, [](void *opaque, int32_t node, int32_t *left, int32_t *right, Vector3 *point, int32_t *face) -> int32_t {
				const auto &context = *static_cast<Context *>(opaque);
				const BVH &b = context.nodes[node];
				if (!b.aabb.intersects_ray(*context.begin, *context.other)) { return 0; }
				if (b.face_index < 0) { *left = b.left; *right = b.right; return 1; }
				const Triangle &tri = context.triangles[b.face_index];
				Face3 f3(context.vertices[tri.indices[0]], context.vertices[tri.indices[1]], context.vertices[tri.indices[2]]);
				if (!f3.intersects_ray(*context.begin, *context.other, point)) { return 0; }
				*face = b.face_index;
				return 2; }, [](void *opaque, int32_t face, const Vector3 *point) {
				auto &context = *static_cast<Context *>(opaque);
				const Triangle &tri = context.triangles[face];
				Face3 f3(context.vertices[tri.indices[0]], context.vertices[tri.indices[1]], context.vertices[tri.indices[2]]);
				*context.point = *point;
				*context.normal = f3.get_plane().get_normal();
				if (context.surface) { *context.surface = tri.surface_index; }
				if (context.face) { *context.face = face; } });
	if (hit && direction.dot(r_normal) > 0) {
		r_normal = -r_normal;
	}
	return hit;
}

bool TriangleMesh::inside_convex_shape(const Plane *p_planes, int p_plane_count, const Vector3 *p_points, int p_point_count, Vector3 p_scale) const {
	if (!valid) {
		return false;
	}
	Transform3D scale(Basis().scaled(p_scale));
	struct Context {
		const BVH *nodes;
		const Triangle *triangles;
		const Vector3 *vertices;
		const Plane *planes;
		int plane_count;
		const Vector3 *points;
		int point_count;
		const Transform3D *scale;
	};
	Context ctx{ bvh.ptr(), triangles.ptr(), vertices.ptr(), p_planes, p_plane_count, p_points, p_point_count, &scale };
	return godot_triangle_mesh_contains(&ctx, bvh.size() - 1, bvh.size(),
			[](void *opaque, int32_t node, int32_t *left, int32_t *right, Vector3 *, int32_t *) -> int32_t {
				const auto &context = *static_cast<Context *>(opaque);
				const BVH &b = context.nodes[node];
				if (!context.scale->xform(b.aabb).intersects_convex_shape(context.planes, context.plane_count, context.points, context.point_count)) {
					return -1;
				}
				if (context.scale->xform(b.aabb).inside_convex_shape(context.planes, context.plane_count)) {
					return 0;
				}
				if (b.face_index < 0) {
					*left = b.left;
					*right = b.right;
					return 1;
				}
				const Triangle &tri = context.triangles[b.face_index];
				for (int j = 0; j < 3; ++j) {
					Vector3 point = context.scale->xform(context.vertices[tri.indices[j]]);
					for (int i = 0; i < context.plane_count; ++i) {
						if (context.planes[i].is_point_over(point)) {
							return -1;
						}
					}
				}
				return 0;
			});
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
