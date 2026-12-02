/**************************************************************************/
/*  quaternion_binds.cpp                                                  */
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

#include "core/math/basis.h"
#include "core/math/quaternion.h"
#include "core/string/ustring.h"

real_t Quaternion::angle_to(const Quaternion &p_to) const {
	return godot_quaternion_angle_to(this, &p_to);
}

Vector3 Quaternion::get_euler(EulerOrder p_order) const {
#ifdef MATH_CHECKS
	ERR_FAIL_COND_V_MSG(!is_normalized(), Vector3(0, 0, 0), "The quaternion " + operator String() + " must be normalized.");
#endif
	return Basis(*this).get_euler(p_order);
}

bool Quaternion::is_equal_approx(const Quaternion &p_quaternion) const {
	return godot_quaternion_is_equal_approx(this, &p_quaternion);
}

bool Quaternion::is_same(const Quaternion &p_quaternion) const {
	return godot_quaternion_is_same(this, &p_quaternion);
}

bool Quaternion::is_finite() const {
	return godot_quaternion_is_finite(this);
}

real_t Quaternion::length() const {
	return godot_quaternion_length(this);
}

void Quaternion::normalize() {
#ifdef MATH_CHECKS
	if (!is_finite()) {
		WARN_PRINT("Quaternion cannot be normalized, the elements should be finite.");
	}
#endif // MATH_CHECKS
	godot_quaternion_normalize(this);
}

Quaternion Quaternion::normalized() const {
	Quaternion out;
	godot_quaternion_normalized(this, &out);
	return out;
}

bool Quaternion::is_normalized() const {
	return godot_quaternion_is_normalized(this, (real_t)UNIT_EPSILON);
}

Quaternion Quaternion::inverse() const {
#ifdef MATH_CHECKS
	ERR_FAIL_COND_V_MSG(!is_normalized(), Quaternion(), "The quaternion " + operator String() + " must be normalized.");
#endif
	Quaternion out;
	godot_quaternion_inverse(this, &out);
	return out;
}

Quaternion Quaternion::log() const {
	Quaternion out;
	godot_quaternion_log(this, &out);
	return out;
}

Quaternion Quaternion::exp() const {
	Quaternion out;
	godot_quaternion_exp(this, (real_t)UNIT_EPSILON, &out);
	return out;
}

// The expmap is derived from axis and angle, so it is not limited to +-360 deg, but log() makes it only within +-360 deg (the singularity)
// and loses the continuity with the neighboring keys beyond it. Makes the expmap from a wider range (the log() result shifted by multiples of 720 deg,
// which keeps the sign of the quaternion) and picks the point closest to p_ln_neighbor.
// The shift is a multiple of two phases of the singularity reparameterization of the expmap (section 3.2.1): https://www.cs.cmu.edu/~spiff/moedit99/expmap.pdf
// Both the quaternion itself and p_ln_neighbor should be relative to the same base quaternion.
Quaternion Quaternion::get_nearest_log(const Quaternion &p_ln_neighbor) const {
	Quaternion out;
	godot_quaternion_get_nearest_log(this, &p_ln_neighbor, &out);
	return out;
}

Quaternion Quaternion::slerp(const Quaternion &p_to, real_t p_weight) const {
#ifdef MATH_CHECKS
	ERR_FAIL_COND_V_MSG(!is_normalized(), Quaternion(), "The start quaternion " + operator String() + " must be normalized.");
	ERR_FAIL_COND_V_MSG(!p_to.is_normalized(), Quaternion(), "The end quaternion " + p_to.operator String() + " must be normalized.");
#endif
	Quaternion out;
	godot_quaternion_slerp(this, &p_to, p_weight, &out);
	return out;
}

Quaternion Quaternion::slerpni(const Quaternion &p_to, real_t p_weight) const {
#ifdef MATH_CHECKS
	ERR_FAIL_COND_V_MSG(!is_normalized(), Quaternion(), "The start quaternion " + operator String() + " must be normalized.");
	ERR_FAIL_COND_V_MSG(!p_to.is_normalized(), Quaternion(), "The end quaternion " + p_to.operator String() + " must be normalized.");
#endif
	Quaternion out;
	godot_quaternion_slerpni(this, &p_to, p_weight, &out);
	return out;
}

Quaternion Quaternion::spherical_cubic_interpolate(const Quaternion &p_b, const Quaternion &p_pre_a, const Quaternion &p_post_b, real_t p_weight) const {
#ifndef MATH_CHECKS
	Quaternion out;
	godot_quaternion_spherical_cubic_interpolate(this, &p_b, &p_pre_a, &p_post_b, p_weight, (real_t)UNIT_EPSILON, &out);
	return out;
#else
#ifdef MATH_CHECKS
	ERR_FAIL_COND_V_MSG(!is_normalized(), Quaternion(), "The start quaternion " + operator String() + " must be normalized.");
	ERR_FAIL_COND_V_MSG(!p_b.is_normalized(), Quaternion(), "The end quaternion " + p_b.operator String() + " must be normalized.");
#endif
	Quaternion from_q = *this;
	Quaternion pre_q = p_pre_a;
	Quaternion to_q = p_b;
	Quaternion post_q = p_post_b;

	// Align flip phases.
	from_q = Basis(from_q).get_rotation_quaternion();
	pre_q = Basis(pre_q).get_rotation_quaternion();
	to_q = Basis(to_q).get_rotation_quaternion();
	post_q = Basis(post_q).get_rotation_quaternion();

	// Flip quaternions to shortest path if necessary.
	bool flip1 = std::signbit(from_q.dot(pre_q));
	pre_q = flip1 ? -pre_q : pre_q;
	bool flip2 = std::signbit(from_q.dot(to_q));
	to_q = flip2 ? -to_q : to_q;
	bool flip3 = flip2 ? to_q.dot(post_q) <= 0 : std::signbit(to_q.dot(post_q));
	post_q = flip3 ? -post_q : post_q;

	// Pre-blend.
	Quaternion blend_q = from_q.slerp(to_q, p_weight).normalized();

	// Calc by Expmap in blend_q space.
	Quaternion ln_from = (blend_q.inverse() * from_q).log();
	Quaternion ln_to = (blend_q.inverse() * to_q).log();
	Quaternion ln_pre = (blend_q.inverse() * pre_q).log();
	Quaternion ln_post = (blend_q.inverse() * post_q).log();
	Quaternion ln = Quaternion(0, 0, 0, 0);
	ln.x = Math::cubic_interpolate(ln_from.x, ln_to.x, ln_pre.x, ln_post.x, p_weight);
	ln.y = Math::cubic_interpolate(ln_from.y, ln_to.y, ln_pre.y, ln_post.y, p_weight);
	ln.z = Math::cubic_interpolate(ln_from.z, ln_to.z, ln_pre.z, ln_post.z, p_weight);
	return blend_q * ln.exp();
#endif
}

Quaternion Quaternion::spherical_cubic_interpolate_in_time(const Quaternion &p_b, const Quaternion &p_pre_a, const Quaternion &p_post_b, real_t p_weight,
		real_t p_b_t, real_t p_pre_a_t, real_t p_post_b_t) const {
#ifndef MATH_CHECKS
	Quaternion out;
	godot_quaternion_spherical_cubic_interpolate_in_time(this, &p_b, &p_pre_a, &p_post_b, p_weight, p_b_t, p_pre_a_t, p_post_b_t, (real_t)UNIT_EPSILON, &out);
	return out;
#else
#ifdef MATH_CHECKS
	ERR_FAIL_COND_V_MSG(!is_normalized(), Quaternion(), "The start quaternion " + operator String() + " must be normalized.");
	ERR_FAIL_COND_V_MSG(!p_b.is_normalized(), Quaternion(), "The end quaternion " + p_b.operator String() + " must be normalized.");
#endif
	Quaternion from_q = *this;
	Quaternion pre_q = p_pre_a;
	Quaternion to_q = p_b;
	Quaternion post_q = p_post_b;

	// Align flip phases.
	from_q = Basis(from_q).get_rotation_quaternion();
	pre_q = Basis(pre_q).get_rotation_quaternion();
	to_q = Basis(to_q).get_rotation_quaternion();
	post_q = Basis(post_q).get_rotation_quaternion();

	// Flip quaternions to shortest path if necessary.
	bool flip1 = std::signbit(from_q.dot(pre_q));
	pre_q = flip1 ? -pre_q : pre_q;
	bool flip2 = std::signbit(from_q.dot(to_q));
	to_q = flip2 ? -to_q : to_q;
	bool flip3 = flip2 ? to_q.dot(post_q) <= 0 : std::signbit(to_q.dot(post_q));
	post_q = flip3 ? -post_q : post_q;

	// Pre-blend.
	Quaternion blend_q = from_q.slerp(to_q, p_weight).normalized();

	// Calc by Expmap in blend_q space.
	Quaternion ln_from = (blend_q.inverse() * from_q).log();
	Quaternion ln_to = (blend_q.inverse() * to_q).log();
	Quaternion ln_pre = (blend_q.inverse() * pre_q).log();
	Quaternion ln_post = (blend_q.inverse() * post_q).log();
	Quaternion ln = Quaternion(0, 0, 0, 0);
	ln.x = Math::cubic_interpolate_in_time(ln_from.x, ln_to.x, ln_pre.x, ln_post.x, p_weight, p_b_t, p_pre_a_t, p_post_b_t);
	ln.y = Math::cubic_interpolate_in_time(ln_from.y, ln_to.y, ln_pre.y, ln_post.y, p_weight, p_b_t, p_pre_a_t, p_post_b_t);
	ln.z = Math::cubic_interpolate_in_time(ln_from.z, ln_to.z, ln_pre.z, ln_post.z, p_weight, p_b_t, p_pre_a_t, p_post_b_t);
	return blend_q * ln.exp();
#endif
}

Quaternion::operator String() const {
	return "(" + String::num_real(x, false) + ", " + String::num_real(y, false) + ", " + String::num_real(z, false) + ", " + String::num_real(w, false) + ")";
}

Vector3 Quaternion::get_axis() const {
	Vector3 out;
	godot_quaternion_get_axis(this, &out);
	return out;
}

real_t Quaternion::get_angle() const {
	return godot_quaternion_get_angle(this);
}

Quaternion::Quaternion(const Vector3 &p_axis, real_t p_angle) {
#ifdef MATH_CHECKS
	ERR_FAIL_COND_MSG(!p_axis.is_normalized(), "The axis Vector3 " + p_axis.operator String() + " must be normalized.");
#endif
	godot_quaternion_from_axis_angle(&p_axis, p_angle, this);
}

// Euler constructor expects a vector containing the Euler angles in the format
// (ax, ay, az), where ax is the angle of rotation around x axis,
// and similar for other axes.
// This implementation uses YXZ convention (Z is the first rotation).
Quaternion Quaternion::from_euler(const Vector3 &p_euler) {
	Quaternion out;
	godot_quaternion_from_euler(&p_euler, &out);
	return out;
}

Quaternion::Quaternion(const Vector3 &p_v0, const Vector3 &p_v1) {
#ifdef MATH_CHECKS
	ERR_FAIL_COND_MSG(p_v0.is_zero_approx() || p_v1.is_zero_approx(), "The vectors must not be zero.");
#endif
	godot_quaternion_from_shortest_arc(&p_v0, &p_v1, this);
}

static_assert(sizeof(Quaternion) == 4 * sizeof(real_t));
static_assert(alignof(Quaternion) == alignof(real_t));
static_assert(offsetof(Quaternion, x) == 0);

static_assert(offsetof(Quaternion, y) == sizeof(real_t));
static_assert(offsetof(Quaternion, z) == 2 * sizeof(real_t));
static_assert(offsetof(Quaternion, w) == 3 * sizeof(real_t));
