/**************************************************************************/
/*  vector4_binds.cpp                                                     */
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

#include "core/math/math_funcs.h"
#include "core/math/vector4.h"
#include "core/math/vector4i.h"
#include "core/string/ustring.h"

// Implemented in Rust.
Vector4::Axis Vector4::min_axis_index() const {
	return static_cast<Vector4::Axis>(godot_vector4_min_axis_index(this));
}
Vector4::Axis Vector4::max_axis_index() const {
	return static_cast<Vector4::Axis>(godot_vector4_max_axis_index(this));
}
bool Vector4::is_equal_approx(const Vector4 &p_vec4) const {
	return godot_vector4_is_equal_approx(this, &p_vec4);
}
bool Vector4::is_same(const Vector4 &p_vec4) const {
	return godot_vector4_is_same(this, &p_vec4);
}
bool Vector4::is_zero_approx() const {
	return godot_vector4_is_zero_approx(this);
}
bool Vector4::is_finite() const {
	return godot_vector4_is_finite(this);
}
real_t Vector4::length() const {
	return godot_vector4_length(this);
}
void Vector4::normalize() {
#ifdef MATH_CHECKS
	if (!is_finite()) {
		WARN_PRINT("Vector4 cannot be normalized, the elements must be finite. Making (0, 0, 0, 0) as a fallback.");
	}
#endif // MATH_CHECKS
	godot_vector4_normalize(this);
}
Vector4 Vector4::normalized() const {
	Vector4 out;
	godot_vector4_normalized(this, &out);
	return out;
}
bool Vector4::is_normalized() const {
	return godot_vector4_is_normalized(this);
}
real_t Vector4::distance_to(const Vector4 &p_to) const {
	return godot_vector4_distance_to(this, &p_to);
}
real_t Vector4::distance_squared_to(const Vector4 &p_to) const {
	return godot_vector4_distance_squared_to(this, &p_to);
}
Vector4 Vector4::direction_to(const Vector4 &p_to) const {
	Vector4 out;
	godot_vector4_direction_to(this, &p_to, &out);
	return out;
}
Vector4 Vector4::abs() const {
	Vector4 out;
	godot_vector4_abs(this, &out);
	return out;
}
Vector4 Vector4::sign() const {
	Vector4 out;
	godot_vector4_sign(this, &out);
	return out;
}
Vector4 Vector4::floor() const {
	Vector4 out;
	godot_vector4_floor(this, &out);
	return out;
}
Vector4 Vector4::ceil() const {
	Vector4 out;
	godot_vector4_ceil(this, &out);
	return out;
}
Vector4 Vector4::round() const {
	Vector4 out;
	godot_vector4_round(this, &out);
	return out;
}
Vector4 Vector4::posmod(real_t p_mod) const {
	Vector4 out;
	godot_vector4_posmod(this, p_mod, &out);
	return out;
}
Vector4 Vector4::posmodv(const Vector4 &p_modv) const {
	Vector4 out;
	godot_vector4_posmodv(this, &p_modv, &out);
	return out;
}
Vector4 Vector4::snapped(const Vector4 &p_step) const {
	Vector4 out;
	godot_vector4_snapped(this, &p_step, &out);
	return out;
}
Vector4 Vector4::snappedf(real_t p_step) const {
	Vector4 out;
	godot_vector4_snappedf(this, p_step, &out);
	return out;
}
void Vector4::snap(const Vector4 &p_step) {
	*this = snapped(p_step);
}
void Vector4::snapf(real_t p_step) {
	*this = snappedf(p_step);
}
Vector4 Vector4::inverse() const {
	Vector4 out;
	godot_vector4_inverse(this, &out);
	return out;
}
Vector4 Vector4::clamp(const Vector4 &p_min, const Vector4 &p_max) const {
	Vector4 out;
	godot_vector4_clamp(this, &p_min, &p_max, &out);
	return out;
}
Vector4 Vector4::clampf(real_t p_min, real_t p_max) const {
	Vector4 out;
	godot_vector4_clampf(this, p_min, p_max, &out);
	return out;
}

// These use Math:: interpolation helpers, which are still C++, so they remain here.
Vector4 Vector4::lerp(const Vector4 &p_to, real_t p_weight) const {
	Vector4 res = *this;
	res.x = Math::lerp(res.x, p_to.x, p_weight);
	res.y = Math::lerp(res.y, p_to.y, p_weight);
	res.z = Math::lerp(res.z, p_to.z, p_weight);
	res.w = Math::lerp(res.w, p_to.w, p_weight);
	return res;
}

Vector4 Vector4::cubic_interpolate(const Vector4 &p_b, const Vector4 &p_pre_a, const Vector4 &p_post_b, real_t p_weight) const {
	Vector4 res = *this;
	res.x = Math::cubic_interpolate(res.x, p_b.x, p_pre_a.x, p_post_b.x, p_weight);
	res.y = Math::cubic_interpolate(res.y, p_b.y, p_pre_a.y, p_post_b.y, p_weight);
	res.z = Math::cubic_interpolate(res.z, p_b.z, p_pre_a.z, p_post_b.z, p_weight);
	res.w = Math::cubic_interpolate(res.w, p_b.w, p_pre_a.w, p_post_b.w, p_weight);
	return res;
}

Vector4 Vector4::cubic_interpolate_in_time(const Vector4 &p_b, const Vector4 &p_pre_a, const Vector4 &p_post_b, real_t p_weight, real_t p_b_t, real_t p_pre_a_t, real_t p_post_b_t) const {
	Vector4 res = *this;
	res.x = Math::cubic_interpolate_in_time(res.x, p_b.x, p_pre_a.x, p_post_b.x, p_weight, p_b_t, p_pre_a_t, p_post_b_t);
	res.y = Math::cubic_interpolate_in_time(res.y, p_b.y, p_pre_a.y, p_post_b.y, p_weight, p_b_t, p_pre_a_t, p_post_b_t);
	res.z = Math::cubic_interpolate_in_time(res.z, p_b.z, p_pre_a.z, p_post_b.z, p_weight, p_b_t, p_pre_a_t, p_post_b_t);
	res.w = Math::cubic_interpolate_in_time(res.w, p_b.w, p_pre_a.w, p_post_b.w, p_weight, p_b_t, p_pre_a_t, p_post_b_t);
	return res;
}

// These conversions depend on Godot's String and Vector4i C++ types, so they remain here.
Vector4::operator String() const {
	return "(" + String::num_real(x, true) + ", " + String::num_real(y, true) + ", " + String::num_real(z, true) + ", " + String::num_real(w, true) + ")";
}

Vector4::operator Vector4i() const {
	return Vector4i(x, y, z, w);
}
