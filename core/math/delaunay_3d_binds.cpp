/**************************************************************************/
/*  delaunay_3d_binds.cpp                                                 */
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

#include "core/math/delaunay_3d.h"

static_assert(sizeof(Vector3) == 3 * sizeof(real_t));
static_assert(sizeof(Vector3i) == 3 * sizeof(int32_t));
static_assert(sizeof(Delaunay3D::OutputSimplex) == 4 * sizeof(uint32_t));

extern "C" {
using RustDelaunay3DMake = void *(*)(void *, const uint32_t *, bool, int32_t *);
using RustDelaunay3DContains = bool (*)(void *, const void *, uint32_t);
using RustDelaunay3DDestroy = void (*)(void *);
using RustDelaunay3DEmit = void (*)(void *, const uint32_t *, size_t);
bool godot_delaunay_3d_tetrahedralize(const Vector3 *p_points, const Vector3 *p_original, const Vector3i *p_positions, size_t p_count, void *p_context, RustDelaunay3DMake p_make, RustDelaunay3DContains p_contains, RustDelaunay3DDestroy p_destroy, RustDelaunay3DEmit p_emit);
}

Vector<Delaunay3D::OutputSimplex> Delaunay3D::tetrahedralize(const Vector<Vector3> &p_points) {
	Vector<OutputSimplex> result;
	const int64_t count = p_points.size();
	if (count < 4) {
		return result;
	}
	ERR_FAIL_COND_V(count > INT32_MAX - 4, result);
	const uint32_t point_count = count;
	Vector<Vector3> normalized_points;
	ERR_FAIL_COND_V(normalized_points.resize(point_count + 4) != OK, result);
	Vector3 *points = normalized_points.ptrw();
	const Vector3 *src_points = p_points.ptr();
	AABB rect;
	for (uint32_t i = 0; i < point_count; i++) {
		if (i == 0) {
			rect.position = src_points[i];
		} else {
			rect.expand_to(src_points[i]);
		}
	}
	// Axis-aligned planar point sets cannot produce a noncoplanar simplex.
	// Avoid division by zero in the grid normalization for such inputs.
	if (rect.size.x == 0 || rect.size.y == 0 || rect.size.z == 0) {
		return result;
	}
	const real_t longest_axis = rect.size[rect.get_longest_axis_index()];
	const Vector3 proportions = Vector3(longest_axis, longest_axis, longest_axis) / rect.size;
	Vector<Vector3i> positions;
	ERR_FAIL_COND_V(positions.resize(point_count) != OK, result);
	Vector3i *positionsw = positions.ptrw();
	for (uint32_t i = 0; i < point_count; i++) {
		points[i] = Vector3(Vector3i((src_points[i] - rect.position) / longest_axis * QUANTIZATION_MAX)) / QUANTIZATION_MAX;
		positionsw[i] = Vector3i(points[i] * proportions * ACCEL_GRID_SIZE).clampi(0, ACCEL_GRID_SIZE - 1);
	}
	const real_t delta_max = Math::sqrt(2.0) * 100.0;
	const Vector3 center(0.5, 0.5, 0.5);
	points[point_count + 0] = center + Vector3(0, 1, 0) * delta_max;
	points[point_count + 1] = center + Vector3(0, -1, 1) * delta_max;
	points[point_count + 2] = center + Vector3(1, -1, -1) * delta_max;
	points[point_count + 3] = center + Vector3(-1, -1, -1) * delta_max;

	struct Context {
		const Vector3 *points;
		Vector3 proportions;
		Vector<OutputSimplex> *result;
	};
	Context ctx{ points, proportions, &result };
	const bool ok = godot_delaunay_3d_tetrahedralize(points, src_points, positions.ptr(), point_count, &ctx, [](void *p_context, const uint32_t *p_ids, bool p_root, int32_t *r_bounds) -> void * {
		const Context &context = *static_cast<const Context *>(p_context);
		Simplex *simplex = memnew(Simplex(p_ids[0], p_ids[1], p_ids[2], p_ids[3]));
		circum_sphere_compute(context.points, simplex);
		if (!p_root) {
			Vector3 sphere_center;
			sphere_center.x = double(simplex->circum_center_x);
			sphere_center.y = double(simplex->circum_center_y);
			sphere_center.z = double(simplex->circum_center_z);
			const real_t radius = Math::sqrt(double(simplex->circum_r2)) + 0.0001;
			const Vector3 extents(radius, radius, radius);
			const Vector3i from = Vector3i((sphere_center - extents) * context.proportions * ACCEL_GRID_SIZE).clampi(0, ACCEL_GRID_SIZE - 1);
			const Vector3i to = Vector3i((sphere_center + extents) * context.proportions * ACCEL_GRID_SIZE).clampi(0, ACCEL_GRID_SIZE - 1);
			for (int i = 0; i < 3; i++) {
				r_bounds[i] = from[i];
				r_bounds[i + 3] = to[i];
			}
		}
		return simplex; }, [](void *p_context, const void *p_simplex, uint32_t p_id) {
		const Context &context = *static_cast<const Context *>(p_context);
		return simplex_contains(context.points, *static_cast<const Simplex *>(p_simplex), p_id); }, [](void *p_simplex) { memdelete(static_cast<Simplex *>(p_simplex)); }, [](void *p_context, const uint32_t *p_indices, size_t p_count) {
		Vector<OutputSimplex> &out = *static_cast<Context *>(p_context)->result;
		ERR_FAIL_COND(p_count > INT32_MAX);
		ERR_FAIL_COND(out.resize(p_count) != OK);
		OutputSimplex *dest = out.ptrw();
		for (size_t i = 0; i < p_count; i++) {
			for (int j = 0; j < 4; j++) {
				dest[i].points[j] = p_indices[i * 4 + j];
			}
		} });
	ERR_FAIL_COND_V(!ok, Vector<OutputSimplex>());
	return result;
}
