/**************************************************************************/
/*  geometry_mesh_rust.h                                                  */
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

#include "core/math/geometry_3d.h"

namespace RustGeometryMesh {
using MeshData = Geometry3D::MeshData;
using EmitVertices = void (*)(void *, const Vector3 *, size_t);
using EmitFace = void (*)(void *, const Plane *, const int32_t *, size_t);
using EmitEdges = void (*)(void *, const MeshData::Edge *, size_t);

static_assert(sizeof(int) == sizeof(int32_t));
static_assert(sizeof(Vector3) == 3 * sizeof(real_t));
static_assert(sizeof(Plane) == 4 * sizeof(real_t));
static_assert(sizeof(MeshData::Edge) == 4 * sizeof(int32_t));
static_assert(alignof(MeshData::Edge) == alignof(int32_t));
static_assert(offsetof(MeshData::Edge, vertex_a) == 0);
static_assert(offsetof(MeshData::Edge, vertex_b) == sizeof(int32_t));
static_assert(offsetof(MeshData::Edge, face_a) == 2 * sizeof(int32_t));
static_assert(offsetof(MeshData::Edge, face_b) == 3 * sizeof(int32_t));

inline void vertices(void *p_context, const Vector3 *p_data, size_t p_count) {
	MeshData &out = *static_cast<MeshData *>(p_context);
	ERR_FAIL_COND(p_count > INT32_MAX);
	out.vertices.resize(p_count);
	for (size_t i = 0; i < p_count; i++) {
		out.vertices[i] = p_data[i];
	}
}

inline void face(void *p_context, const Plane *p_plane, const int32_t *p_indices, size_t p_count) {
	MeshData &out = *static_cast<MeshData *>(p_context);
	ERR_FAIL_COND(p_count > INT32_MAX);
	MeshData::Face f;
	f.plane = *p_plane;
	f.indices.resize(p_count);
	for (size_t i = 0; i < p_count; i++) {
		f.indices[i] = p_indices[i];
	}
	out.faces.push_back(f);
}

inline void edges(void *p_context, const MeshData::Edge *p_data, size_t p_count) {
	MeshData &out = *static_cast<MeshData *>(p_context);
	ERR_FAIL_COND(p_count > INT32_MAX);
	out.edges.resize(p_count);
	for (size_t i = 0; i < p_count; i++) {
		out.edges[i] = p_data[i];
	}
}
} // namespace RustGeometryMesh
