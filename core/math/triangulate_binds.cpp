/**************************************************************************/
/*  triangulate_binds.cpp                                                 */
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

#include "core/math/triangulate.h"

real_t Triangulate::get_area(const Vector<Vector2> &p_contour) {
	return godot_triangulate_get_area(p_contour.ptr(), static_cast<size_t>(p_contour.size()));
}

bool Triangulate::is_inside_triangle(real_t p_ax, real_t p_ay, real_t p_bx, real_t p_by, real_t p_cx, real_t p_cy, real_t p_px, real_t p_py, bool p_include_edges) {
	return godot_triangulate_is_inside_triangle(p_ax, p_ay, p_bx, p_by, p_cx, p_cy, p_px, p_py, p_include_edges);
}

bool Triangulate::triangulate(const Vector<Vector2> &p_contour, Vector<int> &r_result) {
	const int contour_size = p_contour.size();
	if (contour_size < 3) {
		return false;
	}

	// The Rust side writes into a temporary buffer. This preserves the original
	// behavior: failed triangulation must not partially append to r_result.
	const size_t output_capacity = static_cast<size_t>(contour_size - 2) * 3;
	Vector<int> indices;
	indices.resize(static_cast<int>(output_capacity));

	if (!godot_triangulate_triangulate(p_contour.ptr(), static_cast<size_t>(contour_size), reinterpret_cast<int32_t *>(indices.ptrw()), output_capacity)) {
		return false;
	}

	for (int i = 0; i < static_cast<int>(output_capacity); i++) {
		r_result.push_back(indices[i]);
	}
	return true;
}
