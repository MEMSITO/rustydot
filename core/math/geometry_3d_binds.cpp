/**************************************************************************/
/*  geometry_3d_binds.cpp                                                 */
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

#include "core/math/geometry_3d.h"
#include "core/math/geometry_mesh_rust.h"

static_assert(sizeof(Face3) == 9 * sizeof(real_t));

extern "C" {
using RustEmitPlaneArray = void (*)(void *, const Plane *, size_t);
using RustEmitVertexArray = void (*)(void *, const Vector3 *, size_t);
using RustEmitFaceArray = void (*)(void *, const Face3 *, size_t);
using RustEmitMeshFace = RustGeometryMesh::EmitFace;
using RustEmitMeshEdges = RustGeometryMesh::EmitEdges;
using RustEmitIndices = void (*)(void *, const int32_t *, size_t);
void godot_geometry_3d_build_convex_mesh(const Plane *p_planes, size_t p_count, void *p_context, RustEmitVertexArray p_vertices, RustEmitMeshFace p_faces, RustEmitMeshEdges p_edges);
void godot_geometry_3d_compute_convex_mesh_points(const Plane *p_planes, size_t p_count, void *p_context, RustEmitVertexArray p_emit);
void godot_geometry_3d_build_box_planes(const Vector3 *p_extents, void *p_context, RustEmitPlaneArray p_emit);
void godot_geometry_3d_build_cylinder_planes(real_t p_radius, real_t p_height, int32_t p_sides, int32_t p_axis, void *p_context, RustEmitPlaneArray p_emit);
void godot_geometry_3d_build_sphere_planes(real_t p_radius, int32_t p_lats, int32_t p_lons, int32_t p_axis, void *p_context, RustEmitPlaneArray p_emit);
void godot_geometry_3d_build_capsule_planes(real_t p_radius, real_t p_height, int32_t p_sides, int32_t p_lats, int32_t p_axis, void *p_context, RustEmitPlaneArray p_emit);
void godot_geometry_3d_wrap_geometry(const Face3 *p_faces, size_t p_count, real_t *r_error, void *p_context, RustEmitFaceArray p_emit);
bool godot_geometry_3d_remap_mesh(int32_t *r_indices, size_t p_count, Geometry3D::MeshData::Edge *r_edges, size_t p_edge_count, size_t p_vertex_count, void *p_context, RustEmitIndices p_emit);
}

namespace {
template <typename T>
void copy_geometry_vector(void *p_context, const T *p_data, size_t p_count) {
	Vector<T> &out = *static_cast<Vector<T> *>(p_context);
	ERR_FAIL_COND(p_count > INT32_MAX);
	ERR_FAIL_COND(out.resize(p_count) != OK);
	T *dest = out.ptrw();
	for (size_t i = 0; i < p_count; i++) {
		dest[i] = p_data[i];
	}
}
} // namespace

void Geometry3D::get_closest_points_between_segments(const Vector3 &p_p0, const Vector3 &p_p1, const Vector3 &p_q0, const Vector3 &p_q1, Vector3 &r_ps, Vector3 &r_qt) {
	godot_geometry_3d_get_closest_points_between_segments(&p_p0, &p_p1, &p_q0, &p_q1, &r_ps, &r_qt);
}

real_t Geometry3D::get_closest_distance_between_segments(const Vector3 &p_p0, const Vector3 &p_p1, const Vector3 &p_q0, const Vector3 &p_q1) {
	Vector3 ps;
	Vector3 qt;
	get_closest_points_between_segments(p_p0, p_p1, p_q0, p_q1, ps, qt);
	Vector3 st = qt - ps;
	return st.length();
}

void Geometry3D::MeshData::optimize_vertices() {
	LocalVector<int32_t> indices;
	for (const Face &face : faces) {
		for (int index : face.indices) {
			indices.push_back(index);
		}
	}
	Vector<int32_t> order;
	ERR_FAIL_COND(!godot_geometry_3d_remap_mesh(indices.ptr(), indices.size(), edges.ptr(), edges.size(), vertices.size(), &order, copy_geometry_vector<int32_t>));
	uint32_t offset = 0;
	for (Face &face : faces) {
		for (int &index : face.indices) {
			index = indices[offset++];
		}
	}
	LocalVector<Vector3> new_vertices;
	new_vertices.resize(order.size());
	for (int i = 0; i < order.size(); i++) {
		new_vertices[i] = vertices[order[i]];
	}
	vertices = new_vertices;
}

Vector<Face3> Geometry3D::wrap_geometry(const Vector<Face3> &p_array, real_t *r_error) {
	Vector<Face3> result;
	godot_geometry_3d_wrap_geometry(p_array.ptr(), p_array.size(), r_error, &result, copy_geometry_vector<Face3>);
	return result;
}

Geometry3D::MeshData Geometry3D::build_convex_mesh(const Vector<Plane> &p_planes) {
	MeshData mesh;
	godot_geometry_3d_build_convex_mesh(p_planes.ptr(), p_planes.size(), &mesh, RustGeometryMesh::vertices, RustGeometryMesh::face, RustGeometryMesh::edges);
	return mesh;
}

Vector<Plane> Geometry3D::build_box_planes(const Vector3 &p_extents) {
	Vector<Plane> planes;
	godot_geometry_3d_build_box_planes(&p_extents, &planes, copy_geometry_vector<Plane>);
	return planes;
}

Vector<Plane> Geometry3D::build_cylinder_planes(real_t p_radius, real_t p_height, int p_sides, Vector3::Axis p_axis) {
	ERR_FAIL_INDEX_V(p_axis, 3, Vector<Plane>());
	Vector<Plane> planes;
	godot_geometry_3d_build_cylinder_planes(p_radius, p_height, p_sides, p_axis, &planes, copy_geometry_vector<Plane>);
	return planes;
}

Vector<Plane> Geometry3D::build_sphere_planes(real_t p_radius, int p_lats, int p_lons, Vector3::Axis p_axis) {
	ERR_FAIL_INDEX_V(p_axis, 3, Vector<Plane>());
	Vector<Plane> planes;
	godot_geometry_3d_build_sphere_planes(p_radius, p_lats, p_lons, p_axis, &planes, copy_geometry_vector<Plane>);
	return planes;
}

Vector<Plane> Geometry3D::build_capsule_planes(real_t p_radius, real_t p_height, int p_sides, int p_lats, Vector3::Axis p_axis) {
	ERR_FAIL_INDEX_V(p_axis, 3, Vector<Plane>());
	Vector<Plane> planes;
	godot_geometry_3d_build_capsule_planes(p_radius, p_height, p_sides, p_lats, p_axis, &planes, copy_geometry_vector<Plane>);
	return planes;
}

Vector<Vector3> Geometry3D::compute_convex_mesh_points(const Plane *p_planes, int p_plane_count) {
	Vector<Vector3> points;
	if (p_plane_count > 0) {
		godot_geometry_3d_compute_convex_mesh_points(p_planes, p_plane_count, &points, copy_geometry_vector<Vector3>);
	}
	return points;
}

Vector<uint32_t> Geometry3D::generate_edf(const Vector<bool> &p_voxels, const Vector3i &p_size, bool p_negative) {
	ERR_FAIL_COND_V(p_size.x <= 0 || p_size.y <= 0 || p_size.z <= 0, Vector<uint32_t>());
	const uint64_t xy = uint64_t(p_size.x) * uint64_t(p_size.y);
	ERR_FAIL_COND_V(xy > UINT32_MAX / uint64_t(p_size.z), Vector<uint32_t>());
	const uint64_t count = xy * uint64_t(p_size.z);
	ERR_FAIL_COND_V(count != uint64_t(p_voxels.size()) || count > INT32_MAX, Vector<uint32_t>());
	Vector<uint32_t> ret;
	if (ret.resize(count) != OK) {
		return Vector<uint32_t>();
	}
	godot_geometry_3d_generate_edf(p_voxels.ptr(), count, p_size.x, p_size.y, p_size.z, p_negative, ret.ptrw());
	return ret;
}

Vector<int8_t> Geometry3D::generate_sdf8(const Vector<uint32_t> &p_positive, const Vector<uint32_t> &p_negative) {
	ERR_FAIL_COND_V(p_positive.size() != p_negative.size(), Vector<int8_t>());
	Vector<int8_t> ret;
	if (ret.resize(p_positive.size()) != OK) {
		return Vector<int8_t>();
	}
	godot_geometry_3d_generate_sdf8(p_positive.ptr(), p_negative.ptr(), p_positive.size(), ret.ptrw());
	return ret;
}
