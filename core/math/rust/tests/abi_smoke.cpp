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

// Standalone test of the C ABI using the engine's string and IO declarations.
#include "../../../io/io_rust.h"
#include "../../../string/string_rust.h"

#include <cassert>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <string>
#ifdef RUSTYDOT_ACCESSKIT_SMOKE
#include <accesskit.h>
#endif
#ifdef RUSTYDOT_DOUBLE_PRECISION
using Real = double;
#else
using Real = float;
#endif
struct V2 {
	Real x, y;
};
struct Rect2 {
	V2 position, size;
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
struct Plane {
	V3 normal;
	Real d;
};
static_assert(sizeof(Plane) == 4 * sizeof(Real));
static_assert(offsetof(Plane, d) == 3 * sizeof(Real));
static_assert(sizeof(Aabb) == 6 * sizeof(Real));
static_assert(offsetof(Aabb, size) == 3 * sizeof(Real));
struct Pcg {
	uint64_t state, inc, seed, seq;
};
extern "C" {
void godot_os_boot_rect(Real, Real, Real, Real, Rect2 *);
void godot_vector2_slerp(const V2 *, const V2 *, Real, V2 *);
void godot_vector3_bezier_interpolate(const V3 *, const V3 *, const V3 *, const V3 *, Real, V3 *);
Real godot_aabb_get_volume(const Aabb *);
void godot_plane_from_points(const V3 *, const V3 *, const V3 *, int, Plane *);
void godot_plane_normalized(const Plane *, Plane *);
void godot_plane_get_any_perpendicular_normal(const Plane *, V3 *);
bool godot_plane_intersects_ray(const Plane *, const V3 *, const V3 *, V3 *);
bool godot_plane_intersects_segment(const Plane *, const V3 *, const V3 *, V3 *);
void godot_aabb_intersection(const Aabb *, const Aabb *, Aabb *);
void godot_aabb_get_support(const Aabb *, const V3 *, V3 *);
void godot_aabb_get_longest_axis(const Aabb *, V3 *);
void godot_aabb_get_shortest_axis(const Aabb *, V3 *);
bool godot_aabb_smits_intersect_ray(const Aabb *, const V3 *, const V3 *, Real, Real);
bool godot_aabb_find_intersects_ray(const Aabb *, const V3 *, const V3 *, bool *, V3 *, V3 *);
bool godot_aabb_intersects_segment(const Aabb *, const V3 *, const V3 *, V3 *, V3 *);
bool godot_aabb_has_point(const Aabb *, const V3 *);
void godot_aabb_expand_to(Aabb *, const V3 *);
float rustydot_math_angle_difference_f32(float, float);
double rustydot_math_angle_difference_f64(double, double);
void godot_color_set_ok_hsl(float, float, float, float, Color *);
uint32_t godot_color_to_rgbe9995(const Color *);
void godot_random_pcg_seed(Pcg *, uint64_t);
uint32_t godot_random_pcg_rand(Pcg *);
int64_t godot_random_pcg_weighted(Pcg *, const float *, size_t);
}
static bool equal_v3(const V3 &a, const V3 &b) {
	return a.x == b.x && a.y == b.y && a.z == b.z;
}

static void test_plane_and_aabb() {
	const V3 p1{ 0, 0, 2 }, p2{ 1, 0, 2 }, p3{ 0, 1, 2 };
	Plane plane{};
	godot_plane_from_points(&p1, &p2, &p3, 0, &plane);
	assert(equal_v3(plane.normal, { 0, 0, -1 }) && plane.d == -2);
	godot_plane_from_points(&p1, &p2, &p3, 1, &plane);
	assert(equal_v3(plane.normal, { 0, 0, 1 }) && plane.d == 2);
	const Plane unnormalized{ { 0, 0, 2 }, 4 };
	godot_plane_normalized(&unnormalized, &plane);
	assert(equal_v3(plane.normal, { 0, 0, 1 }) && plane.d == 2);
	V3 result{};
	godot_plane_get_any_perpendicular_normal(&plane, &result);
	assert(equal_v3(result, { 1, 0, 0 }));
	const V3 ray_from{ 1, 1, 4 }, ray_dir{ 0, 0, -1 }, ray_end{ 1, 1, 0 };
	assert(godot_plane_intersects_ray(&plane, &ray_from, &ray_dir, &result));
	assert(equal_v3(result, { 1, 1, 2 }));
	assert(godot_plane_intersects_segment(&plane, &ray_from, &ray_end, &result));
	assert(equal_v3(result, { 1, 1, 2 }));
	assert(godot_plane_intersects_segment(&plane, &ray_from, &ray_end, nullptr));

	const Aabb box{ { 0, 0, 0 }, { 2, 3, 4 } }, other{ { 1, 1, 1 }, { 2, 3, 4 } };
	Aabb intersection{};
	godot_aabb_intersection(&box, &other, &intersection);
	assert(equal_v3(intersection.position, { 1, 1, 1 }) && equal_v3(intersection.size, { 1, 2, 3 }));
	const V3 direction{ 1, -1, 1 };
	godot_aabb_get_support(&box, &direction, &result);
	assert(equal_v3(result, { 2, 0, 4 }));
	godot_aabb_get_longest_axis(&box, &result);
	assert(equal_v3(result, { 0, 0, 1 }));
	godot_aabb_get_shortest_axis(&box, &result);
	assert(equal_v3(result, { 1, 0, 0 }));
	const V3 from{ -1, 1, 1 }, dir{ 1, 0, 0 }, end{ 3, 1, 1 };
	assert(godot_aabb_smits_intersect_ray(&box, &from, &dir, 0, 10));
	bool inside = true;
	V3 normal{};
	assert(godot_aabb_find_intersects_ray(&box, &from, &dir, &inside, &result, &normal));
	assert(!inside && equal_v3(result, { 0, 1, 1 }) && equal_v3(normal, { -1, 0, 0 }));
	assert(godot_aabb_intersects_segment(&box, &from, &end, &result, &normal));
	assert(equal_v3(result, { 0, 1, 1 }) && equal_v3(normal, { -1, 0, 0 }));
	assert(godot_aabb_intersects_segment(&box, &from, &end, nullptr, nullptr));
	const V3 point{ 1, 1, 1 };
	assert(godot_aabb_has_point(&box, &point));
	assert(!godot_aabb_has_point(&box, &from));
	Aabb expanded = box;
	godot_aabb_expand_to(&expanded, &end);
	assert(equal_v3(expanded.size, { 3, 3, 4 }));
	godot_aabb_expand_to(&expanded, &expanded.position);
	assert(equal_v3(expanded.size, { 3, 3, 4 }));
}

static void test_string_abi() {
	assert(rd_string_hash32(nullptr, 0) == 5381);
	assert(rd_string_lower(U'\u03a9') == U'\u03c9');
	RdStringRange part{};
	rd_string_slice(U"\u03b1::\u03b2", 4, U"::", 2, 1, &part);
	assert(part.start == 3 && part.length == 1);

	const RdStringPiece pieces[] = { { "a", 1, true }, { U"\u03b2", 1, false }, { nullptr, 0, false } };
	std::u32string result;
	auto allocate = [](void *p_context, size_t p_length) {
		auto &value = *static_cast<std::u32string *>(p_context);
		value.resize(p_length);
		return value.data();
	};
	rd_string_join(pieces, 3, U"/", 1, allocate, &result);
	assert(result == U"a/\u03b2/");
}

static void test_io_abi() {
	char32_t text[20]{};
	const size_t len = rd_io_uid_encode(INT64_MAX, text);
	assert(std::u32string(text, len) == U"uid://d4n4ub6itg400");
	assert(rd_io_uid_decode(text, len) == INT64_MAX);
	assert(rd_io_uid_decode(nullptr, 0) == -1);

	uint8_t address[16]{};
	assert(rd_io_ip_parse(U"::ffff:127.0.0.1", 16, address));
	assert(address[10] == 255 && address[11] == 255 && address[12] == 127 && address[15] == 1);
	char ip[40];
	rd_io_ip_format(address, ip);
	assert(std::string(ip) == "127.0.0.1");

	const RdIoField fields[] = { { U"a,b", 3 }, { nullptr, 0 }, { U"\u03b2", 1 } };
	std::u32string line;
	auto emit = [](void *p_context, const char32_t *p_text, size_t p_size) {
		static_cast<std::u32string *>(p_context)->assign(p_text, p_size);
	};
	rd_io_csv_encode(fields, 3, U',', emit, &line);
	assert(line == U"\"a,b\",,\u03b2");

	RdIoLayout layout{};
	rd_io_image_layout(7, 5, 5, -1, false, &layout);
	assert(layout.bytes == 168 && layout.width == 1 && layout.height == 1 && layout.levels == 2);
}

int main() {
	test_io_abi();
	test_string_abi();
#ifdef RUSTYDOT_ACCESSKIT_SMOKE
	// Force the linker and executable to use the real AccessKit C API as well
	// as the math API. Merely linking an unused archive would not test this.
	accesskit_node *node = accesskit_node_new(ACCESSKIT_ROLE_WINDOW);
	assert(node != nullptr);
	accesskit_node_set_label(node, "Rustydot combined staticlib");
	accesskit_node_free(node);
#endif
	Rect2 boot{};
	godot_os_boot_rect(800, 600, 100, 100, &boot);
	assert(boot.position.x == 100 && boot.position.y == 0 && boot.size.x == 600 && boot.size.y == 600);
	test_plane_and_aabb();
	V2 a{ 1, 0 }, b{ 0, 1 }, out{};
	godot_vector2_slerp(&a, &b, Real(0.5), &out);
	assert(std::abs(out.x - Real(0.70710678118)) < 1e-5 && std::abs(out.y - out.x) < 1e-5);
	V3 p{ 1, 2, 3 }, q{ 4, 5, 6 }, v{};
	godot_vector3_bezier_interpolate(&p, &p, &q, &q, Real(1), &v);
	assert(v.x == q.x && v.y == q.y && v.z == q.z);
	Aabb box{ { 0, 0, 0 }, { 2, 3, 4 } };
	assert(godot_aabb_get_volume(&box) == 24);
	assert(std::abs(rustydot_math_angle_difference_f32(0, 1) - 1) < 1e-5);
	assert(std::abs(rustydot_math_angle_difference_f64(0, 1) - 1) < 1e-12);
	Color c{};
	godot_color_set_ok_hsl(0, 0, 1, 0.5, &c);
	assert(c.r == 1 && c.g == 1 && c.b == 1 && c.a == 0.5f);
	assert(godot_color_to_rgbe9995(&c) == 0x84020100u);
	Pcg x{ 0, 0, 0, 54 }, y = x;
	godot_random_pcg_seed(&x, 42);
	godot_random_pcg_seed(&y, 42);
	// Reference PCG32 sequence for initstate=42, initseq=54.
	const uint32_t expected[] = { 0xa15c02b7u, 0x7b47f409u, 0xba1d3330u, 0x83d2f293u, 0xbfa4784bu, 0xcbed606eu };
	for (uint32_t value : expected) {
		assert(godot_random_pcg_rand(&x) == value);
		assert(godot_random_pcg_rand(&y) == value);
	}
	const float weights[]{ 0, 1, 0 };
	assert(godot_random_pcg_weighted(&x, weights, 3) == 1);
}
