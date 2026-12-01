/**************************************************************************/
/*  a_star_rust.h                                                         */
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
#include "core/math/vector2.h"

#include <cstddef>
#include <cstdint>

// Point pointers are opaque handles owned by C++; valid for one synchronous search.
static_assert(sizeof(bool) == 1);
struct RustAStarCallbacks {
	bool (*enabled)(void *, void *);
	size_t (*neighbors)(void *, void *);
	void *(*neighbor)(void *, void *, size_t);
	bool (*edge)(void *, void *, void *, real_t *);
	real_t (*estimate)(void *, void *, void *);
	real_t (*compute)(void *, void *, void *);
	void (*previous)(void *, void *, void *);
};
extern "C" {
bool godot_astar_solve(void *ctx, const RustAStarCallbacks *cb, void *begin, void *end, bool partial, void **closest);
using RustAStarBulkNeighbors = size_t (*)(void *, void *, void *const **);
bool godot_astar_solve_bulk(void *ctx, const RustAStarCallbacks *cb, RustAStarBulkNeighbors bulk, void *begin, void *end, bool partial, void **closest);
real_t godot_astar_grid_heuristic(int32_t kind, int32_t x, int32_t y, int32_t tx, int32_t ty);
bool godot_astar_grid_jump(const bool *mask, size_t mask_len, int32_t ox, int32_t oy, int32_t width, int32_t height, int32_t mode, int32_t fx, int32_t fy, int32_t tx, int32_t ty, int32_t ex, int32_t ey, int32_t *rx, int32_t *ry);
size_t godot_astar_grid_neighbors(const bool *mask, size_t mask_len, int32_t ox, int32_t oy, int32_t width, int32_t height, int32_t mode, int32_t x, int32_t y, int32_t *out);
}
