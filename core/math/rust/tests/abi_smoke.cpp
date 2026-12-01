/**************************************************************************/
/*  abi_smoke.cpp                                                         */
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

// Standalone C ABI smoke test. Does not require the engine's C++ headers.
#include <cassert>
#include <cmath>
#include <cstddef>
#include <cstdint>
#ifdef RUSTYDOT_DOUBLE_PRECISION
using Real = double;
#else
using Real = float;
#endif
struct V2 {
	Real x, y;
};
struct V3 {
	Real x, y, z;
};
struct Color {
	float r, g, b, a;
};
struct Aabb {
	V3 position, size;
};
struct Pcg {
	uint64_t state, inc, seed, seq;
};
extern "C" {
void godot_vector2_slerp(const V2 *, const V2 *, Real, V2 *);
void godot_vector3_bezier_interpolate(const V3 *, const V3 *, const V3 *, const V3 *, Real, V3 *);
Real godot_aabb_get_volume(const Aabb *);
float godot_math_angle_difference_f32(float, float);
double godot_math_angle_difference_f64(double, double);
void godot_color_set_ok_hsl(float, float, float, float, Color *);
uint32_t godot_color_to_rgbe9995(const Color *);
void godot_random_pcg_seed(Pcg *, uint64_t);
uint32_t godot_random_pcg_rand(Pcg *);
int64_t godot_random_pcg_weighted(Pcg *, const float *, size_t);
}
int main() {
	V2 a{ 1, 0 }, b{ 0, 1 }, out{};
	godot_vector2_slerp(&a, &b, Real(0.5), &out);
	assert(std::abs(out.x - Real(0.70710678118)) < 1e-5 && std::abs(out.y - out.x) < 1e-5);
	V3 p{ 1, 2, 3 }, q{ 4, 5, 6 }, v{};
	godot_vector3_bezier_interpolate(&p, &p, &q, &q, Real(1), &v);
	assert(v.x == q.x && v.y == q.y && v.z == q.z);
	Aabb box{ { 0, 0, 0 }, { 2, 3, 4 } };
	assert(godot_aabb_get_volume(&box) == 24);
	assert(std::abs(godot_math_angle_difference_f32(0, 1) - 1) < 1e-5);
	assert(std::abs(godot_math_angle_difference_f64(0, 1) - 1) < 1e-12);
	Color c{};
	godot_color_set_ok_hsl(0, 0, 1, 0.5, &c);
	assert(c.r == 1 && c.g == 1 && c.b == 1 && c.a == 0.5f);
	assert(godot_color_to_rgbe9995(&c) == 0x84020100u);
	Pcg x{ 0, 0, 0, 54 }, y = x;
	godot_random_pcg_seed(&x, 42);
	godot_random_pcg_seed(&y, 42);
	assert(godot_random_pcg_rand(&x) == godot_random_pcg_rand(&y));
	const float weights[]{ 0, 1, 0 };
	assert(godot_random_pcg_weighted(&x, weights, 3) == 1);
}
