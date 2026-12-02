/**************************************************************************/
/*  delaunay_2d_binds.cpp                                                 */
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

#include "core/math/delaunay_2d.h"

static_assert(sizeof(int) == sizeof(int32_t));
static_assert(sizeof(Vector2) == 2 * sizeof(real_t));
static_assert(offsetof(Delaunay2D::Triangle, points) == 0);
static_assert(offsetof(Delaunay2D::Triangle, circum_center) == ((3 * sizeof(int32_t) + alignof(real_t) - 1) / alignof(real_t)) * alignof(real_t));
static_assert(offsetof(Delaunay2D::Triangle, circum_radius_squared) == offsetof(Delaunay2D::Triangle, circum_center) + sizeof(Vector2));
static_assert(sizeof(Delaunay2D::Triangle) == offsetof(Delaunay2D::Triangle, circum_radius_squared) + sizeof(real_t));
static_assert(alignof(Delaunay2D::Triangle) == alignof(real_t));

extern "C" {
using RustDelaunay2DEmit = void (*)(void *, const Delaunay2D::Triangle *, size_t);
void godot_delaunay_2d_triangulate(const Vector2 *p_points, size_t p_count, void *p_context, RustDelaunay2DEmit p_emit);
bool godot_delaunay_2d_create_triangle(const Vector2 *p_points, size_t p_count, int32_t p_a, int32_t p_b, int32_t p_c, Delaunay2D::Triangle *r_out);
}

Delaunay2D::Triangle Delaunay2D::create_triangle(const Vector<Vector2> &p_vertices, int p_a, int p_b, int p_c) {
	Triangle triangle(p_a, p_b, p_c);
	triangle.circum_radius_squared = 0;
	ERR_FAIL_COND_V(!godot_delaunay_2d_create_triangle(p_vertices.ptr(), p_vertices.size(), p_a, p_b, p_c, &triangle), triangle);
	return triangle;
}

Vector<Delaunay2D::Triangle> Delaunay2D::triangulate(const Vector<Vector2> &p_points) {
	Vector<Triangle> result;
	godot_delaunay_2d_triangulate(p_points.ptr(), p_points.size(), &result, [](void *p_context, const Triangle *p_data, size_t p_count) {
		Vector<Triangle> &out = *static_cast<Vector<Triangle> *>(p_context);
		ERR_FAIL_COND(p_count > INT32_MAX);
		ERR_FAIL_COND(out.resize(p_count) != OK);
		Triangle *dest = out.ptrw();
		for (size_t i = 0; i < p_count; i++) {
			dest[i] = p_data[i];
		}
	});
	return result;
}
