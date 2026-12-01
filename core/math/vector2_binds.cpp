/**************************************************************************/
/*  vector2_binds.cpp                                                     */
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

#include "core/math/vector2.h"
#include "core/math/vector2i.h"
#include "core/string/ustring.h"

real_t Vector2::angle() const {
	return godot_vector2_angle(this);
}
Vector2 Vector2::from_angle(real_t p_angle) {
	Vector2 out;
	godot_vector2_from_angle(p_angle, &out);
	return out;
}
real_t Vector2::length() const {
	return godot_vector2_length(this);
}
real_t Vector2::length_squared() const {
	return godot_vector2_length_squared(this);
}
void Vector2::normalize() {
	godot_vector2_normalize(this);
}
Vector2 Vector2::normalized() const {
	Vector2 out;
	godot_vector2_normalized(this, &out);
	return out;
}
extern "C" bool godot_vector2_is_normalized_with_tolerance(const Vector2 *v, real_t tolerance);

bool Vector2::is_normalized() const {
	return godot_vector2_is_normalized_with_tolerance(this, static_cast<real_t>(UNIT_EPSILON));
}
real_t Vector2::distance_to(const Vector2 &p_vector2) const {
	return godot_vector2_distance_to(this, &p_vector2);
}
real_t Vector2::distance_squared_to(const Vector2 &p_vector2) const {
	return godot_vector2_distance_squared_to(this, &p_vector2);
}
real_t Vector2::angle_to(const Vector2 &p_vector2) const {
	return godot_vector2_angle_to(this, &p_vector2);
}
real_t Vector2::angle_to_point(const Vector2 &p_vector2) const {
	return godot_vector2_angle_to_point(this, &p_vector2);
}
real_t Vector2::dot(const Vector2 &p_other) const {
	return godot_vector2_dot(this, &p_other);
}
real_t Vector2::cross(const Vector2 &p_other) const {
	return godot_vector2_cross(this, &p_other);
}
Vector2 Vector2::sign() const {
	Vector2 out;
	godot_vector2_sign(this, &out);
	return out;
}
Vector2 Vector2::floor() const {
	Vector2 out;
	godot_vector2_floor(this, &out);
	return out;
}
Vector2 Vector2::ceil() const {
	Vector2 out;
	godot_vector2_ceil(this, &out);
	return out;
}
Vector2 Vector2::round() const {
	Vector2 out;
	godot_vector2_round(this, &out);
	return out;
}
Vector2 Vector2::rotated(real_t p_by) const {
	Vector2 out;
	godot_vector2_rotated(this, p_by, &out);
	return out;
}
Vector2 Vector2::posmod(real_t p_mod) const {
	Vector2 out;
	godot_vector2_posmod(this, p_mod, &out);
	return out;
}
Vector2 Vector2::posmodv(const Vector2 &p_modv) const {
	Vector2 out;
	godot_vector2_posmodv(this, &p_modv, &out);
	return out;
}
Vector2 Vector2::project(const Vector2 &p_to) const {
	Vector2 out;
	godot_vector2_project(this, &p_to, &out);
	return out;
}
Vector2 Vector2::clamp(const Vector2 &p_min, const Vector2 &p_max) const {
	Vector2 out;
	godot_vector2_clamp(this, &p_min, &p_max, &out);
	return out;
}
Vector2 Vector2::clampf(real_t p_min, real_t p_max) const {
	Vector2 out;
	godot_vector2_clampf(this, p_min, p_max, &out);
	return out;
}
Vector2 Vector2::snapped(const Vector2 &p_step) const {
	Vector2 out;
	godot_vector2_snapped(this, &p_step, &out);
	return out;
}
Vector2 Vector2::snappedf(real_t p_step) const {
	Vector2 out;
	godot_vector2_snappedf(this, p_step, &out);
	return out;
}
Vector2 Vector2::limit_length(real_t p_len) const {
	Vector2 out;
	godot_vector2_limit_length(this, p_len, &out);
	return out;
}
Vector2 Vector2::move_toward(const Vector2 &p_to, real_t p_delta) const {
	Vector2 out;
	godot_vector2_move_toward(this, &p_to, p_delta, &out);
	return out;
}

Vector2 Vector2::slide(const Vector2 &p_normal) const {
#ifdef MATH_CHECKS
	ERR_FAIL_COND_V_MSG(!p_normal.is_normalized(), Vector2(), "The normal Vector2 " + p_normal.operator String() + "must be normalized.");
#endif
	Vector2 out;
	godot_vector2_slide(this, &p_normal, &out);
	return out;
}
Vector2 Vector2::bounce(const Vector2 &p_normal) const {
	return -reflect(p_normal);
}
Vector2 Vector2::reflect(const Vector2 &p_normal) const {
#ifdef MATH_CHECKS
	ERR_FAIL_COND_V_MSG(!p_normal.is_normalized(), Vector2(), "The normal Vector2 " + p_normal.operator String() + "must be normalized.");
#endif
	Vector2 out;
	godot_vector2_reflect(this, &p_normal, &out);
	return out;
}
bool Vector2::is_equal_approx(const Vector2 &p_v) const {
	return godot_vector2_is_equal_approx(this, &p_v);
}
bool Vector2::is_same(const Vector2 &p_v) const {
	return godot_vector2_is_same(this, &p_v);
}
bool Vector2::is_zero_approx() const {
	return godot_vector2_is_zero_approx(this);
}
bool Vector2::is_finite() const {
	return godot_vector2_is_finite(this);
}

// These conversions depend on Godot's String and Vector2i C++ types, so they remain here.
Vector2::operator String() const {
	return "(" + String::num_real(x, true) + ", " + String::num_real(y, true) + ")";
}
Vector2::operator Vector2i() const {
	return Vector2i(x, y);
}
