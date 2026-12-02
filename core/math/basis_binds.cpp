/**************************************************************************/
/*  basis_binds.cpp                                                       */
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
#include "core/math/math_funcs.h"
#include "core/string/ustring.h"

#define cofac(row1, col1, row2, col2) \
	(rows[row1][col1] * rows[row2][col2] - rows[row1][col2] * rows[row2][col1])

extern "C" {
void godot_basis_get_euler_normalized(const Basis *a, int32_t order, Vector3 *out);
void godot_basis_get_rotation_axis_angle(const Basis *a, Vector3 *axis, real_t *angle);
void godot_basis_get_rotation_axis_angle_local(const Basis *a, Vector3 *axis, real_t *angle);
void godot_basis_rotate_to_align(Basis *a, const Vector3 *start, const Vector3 *end);
}

void Basis::invert() {
#ifdef MATH_CHECKS
	const real_t det = rows[0][0] * cofac(1, 1, 2, 2) + rows[0][1] * cofac(1, 2, 2, 0) + rows[0][2] * cofac(1, 0, 2, 1);
	ERR_FAIL_COND(det == 0);
#endif
	godot_basis_invert(this);
}

void Basis::orthonormalize() {
	godot_basis_orthonormalize(this);
}

Basis Basis::orthonormalized() const {
	Basis out;
	godot_basis_orthonormalized(this, &out);
	return out;
}

void Basis::orthogonalize() {
	godot_basis_orthogonalize(this);
}

Basis Basis::orthogonalized() const {
	Basis out;
	godot_basis_orthogonalized(this, &out);
	return out;
}

// Returns true if the basis vectors are orthogonal (perpendicular), so it has no skew or shear, and can be decomposed into rotation and scale.
// See https://en.wikipedia.org/wiki/Orthogonal_basis
bool Basis::is_orthogonal() const {
	return godot_basis_is_orthogonal(this);
}

// Returns true if the basis vectors are orthonormal (orthogonal and normalized), so it has no scale, skew, or shear.
// See https://en.wikipedia.org/wiki/Orthonormal_basis
bool Basis::is_orthonormal() const {
	return godot_basis_is_orthonormal(this);
}

// Returns true if the basis is conformal (orthogonal, uniform scale, preserves angles and distance ratios).
// See https://en.wikipedia.org/wiki/Conformal_linear_transformation
bool Basis::is_conformal() const {
	return godot_basis_is_conformal(this);
}

// Returns true if the basis only has diagonal elements, so it may only have scale or flip, but no rotation, skew, or shear.
bool Basis::is_diagonal() const {
	return godot_basis_is_diagonal(this);
}

// Returns true if the basis is a pure rotation matrix, so it has no scale, skew, shear, or flip.
bool Basis::is_rotation() const {
	return godot_basis_is_rotation(this, (real_t)UNIT_EPSILON);
}

#ifdef MATH_CHECKS
// This method is only used once, in diagonalize. If it's desired elsewhere, feel free to remove the #ifdef.
bool Basis::is_symmetric() const {
	return godot_basis_is_symmetric(this);
}
#endif

Basis Basis::diagonalize() {
#ifdef MATH_CHECKS
	ERR_FAIL_COND_V(!is_symmetric(), Basis());
#endif
	Basis out;
	godot_basis_diagonalize(this, &out);
	return out;
}

Basis Basis::inverse() const {
#ifdef MATH_CHECKS
	Basis inv = *this;
	inv.invert();
	return inv;
#else
	Basis out;
	godot_basis_inverse(this, &out);
	return out;
#endif
}

void Basis::transpose() {
	godot_basis_transpose(this);
}

Basis Basis::transposed() const {
	Basis out;
	godot_basis_transposed(this, &out);
	return out;
}

Basis Basis::from_scale(const Vector3 &p_scale) {
	Basis out;
	godot_basis_from_scale(&p_scale, &out);
	return out;
}

// Multiplies the matrix from left by the scaling matrix: M -> S.M
// See the comment for Basis::rotated for further explanation.
void Basis::scale(const Vector3 &p_scale) {
	godot_basis_scale(this, &p_scale);
}

Basis Basis::scaled(const Vector3 &p_scale) const {
	Basis out;
	godot_basis_scaled(this, &p_scale, &out);
	return out;
}

void Basis::scale_local(const Vector3 &p_scale) {
	godot_basis_scale_local(this, &p_scale);
}

void Basis::scale_orthogonal(const Vector3 &p_scale) {
	godot_basis_scale_orthogonal(this, &p_scale);
}

Basis Basis::scaled_orthogonal(const Vector3 &p_scale) const {
	Basis out;
	godot_basis_scaled_orthogonal(this, &p_scale, &out);
	return out;
}

real_t Basis::get_uniform_scale() const {
	return godot_basis_get_uniform_scale(this);
}

Basis Basis::scaled_local(const Vector3 &p_scale) const {
	Basis out;
	godot_basis_scaled_local(this, &p_scale, &out);
	return out;
}

Vector3 Basis::get_scale_abs() const {
	Vector3 out;
	godot_basis_get_scale_abs(this, &out);
	return out;
}

Vector3 Basis::get_scale_global() const {
	Vector3 out;
	godot_basis_get_scale_global(this, &out);
	return out;
}

// get_scale works with get_rotation, use get_scale_abs if you need to enforce positive signature.
Vector3 Basis::get_scale() const {
	Vector3 out;
	godot_basis_get_scale(this, &out);
	return out;
}

// Decomposes a Basis into a rotation-reflection matrix (an element of the group O(3)) and a positive scaling matrix as B = O.S.
// Returns the rotation-reflection matrix via reference argument, and scaling information is returned as a Vector3.
// This (internal) function is too specific and named too ugly to expose to users, and probably there's no need to do so.
Vector3 Basis::rotref_posscale_decomposition(Basis &r_rotref) const {
#ifdef MATH_CHECKS
	ERR_FAIL_COND_V(determinant() == 0, Vector3());

	Basis m = transposed() * (*this);
	ERR_FAIL_COND_V(!m.is_diagonal(), Vector3());
#endif
	Vector3 scale = get_scale();
	Basis inv_scale = Basis().scaled(scale.inverse()); // this will also absorb the sign of scale
	r_rotref = (*this) * inv_scale;

#ifdef MATH_CHECKS
	ERR_FAIL_COND_V(!r_rotref.is_orthogonal(), Vector3());
#endif
	return scale.abs();
}

// Multiplies the matrix from left by the rotation matrix: M -> R.M
// Note that this does *not* rotate the matrix itself.
//
// The main use of Basis is as Transform.basis, which is used by the transformation matrix
// of 3D object. Rotate here refers to rotation of the object (which is R * (*this)),
// not the matrix itself (which is R * (*this) * R.transposed()).
Basis Basis::rotated(const Vector3 &p_axis, real_t p_angle) const {
	return Basis(p_axis, p_angle) * (*this);
}

void Basis::rotate(const Vector3 &p_axis, real_t p_angle) {
	*this = rotated(p_axis, p_angle);
}

void Basis::rotate_local(const Vector3 &p_axis, real_t p_angle) {
	// performs a rotation in object-local coordinate system:
	// M -> (M.R.Minv).M = M.R.
	*this = rotated_local(p_axis, p_angle);
}

Basis Basis::rotated_local(const Vector3 &p_axis, real_t p_angle) const {
	return (*this) * Basis(p_axis, p_angle);
}

Basis Basis::rotated(const Vector3 &p_euler, EulerOrder p_order) const {
	return Basis::from_euler(p_euler, p_order) * (*this);
}

void Basis::rotate(const Vector3 &p_euler, EulerOrder p_order) {
	*this = rotated(p_euler, p_order);
}

Basis Basis::rotated(const Quaternion &p_quaternion) const {
	return Basis(p_quaternion) * (*this);
}

void Basis::rotate(const Quaternion &p_quaternion) {
	*this = rotated(p_quaternion);
}

Vector3 Basis::get_euler_normalized(EulerOrder p_order) const {
#ifdef MATH_CHECKS
	// Assumes that the matrix can be decomposed into a proper rotation and scaling matrix as M = R.S,
	// and returns the Euler angles corresponding to the rotation part, complementing get_scale().
	// See the comment in get_scale() for further information.
	Basis m = orthonormalized();
	real_t det = m.determinant();
	if (det < 0) {
		// Ensure that the determinant is 1, such that result is a proper rotation matrix which can be represented by Euler angles.
		m.scale(Vector3(-1, -1, -1));
	}

	return m.get_euler(p_order);
#else
	ERR_FAIL_COND_V_MSG(static_cast<int32_t>(p_order) < 0 || static_cast<int32_t>(p_order) > 5, Vector3(), "Invalid parameter for get_euler(order)");
	Vector3 out;
	godot_basis_get_euler_normalized(this, static_cast<int32_t>(p_order), &out);
	return out;
#endif
}

Quaternion Basis::get_rotation_quaternion() const {
#ifndef MATH_CHECKS
	Quaternion out;
	godot_basis_get_rotation_quaternion(this, &out);
	return out;
#else
	// Assumes that the matrix can be decomposed into a proper rotation and scaling matrix as M = R.S,
	// and returns the Euler angles corresponding to the rotation part, complementing get_scale().
	// See the comment in get_scale() for further information.
	Basis m = orthonormalized();
	real_t det = m.determinant();
	if (det < 0) {
		// Ensure that the determinant is 1, such that result is a proper rotation matrix which can be represented by Euler angles.
		m.scale(Vector3(-1, -1, -1));
	}

	return m.get_quaternion();
#endif
}

void Basis::rotate_to_align(Vector3 p_start_direction, Vector3 p_end_direction) {
#ifdef MATH_CHECKS
	// Takes two vectors and rotates the basis from the first vector to the second vector.
	// Adopted from: https://gist.github.com/kevinmoran/b45980723e53edeb8a5a43c49f134724
	const Vector3 axis = p_start_direction.cross(p_end_direction).normalized();
	if (axis.length_squared() != 0) {
		real_t dot = p_start_direction.dot(p_end_direction);
		dot = CLAMP(dot, -1.0f, 1.0f);
		const real_t angle_rads = Math::acos(dot);
		*this = Basis(axis, angle_rads) * (*this);
	}
#else
	godot_basis_rotate_to_align(this, &p_start_direction, &p_end_direction);
#endif
}

void Basis::get_rotation_axis_angle(Vector3 &p_axis, real_t &p_angle) const {
#ifdef MATH_CHECKS
	// Assumes that the matrix can be decomposed into a proper rotation and scaling matrix as M = R.S,
	// and returns the Euler angles corresponding to the rotation part, complementing get_scale().
	// See the comment in get_scale() for further information.
	Basis m = orthonormalized();
	real_t det = m.determinant();
	if (det < 0) {
		// Ensure that the determinant is 1, such that result is a proper rotation matrix which can be represented by Euler angles.
		m.scale(Vector3(-1, -1, -1));
	}

	m.get_axis_angle(p_axis, p_angle);
#else
	godot_basis_get_rotation_axis_angle(this, &p_axis, &p_angle);
#endif
}

void Basis::get_rotation_axis_angle_local(Vector3 &p_axis, real_t &p_angle) const {
#ifdef MATH_CHECKS
	// Assumes that the matrix can be decomposed into a proper rotation and scaling matrix as M = R.S,
	// and returns the Euler angles corresponding to the rotation part, complementing get_scale().
	// See the comment in get_scale() for further information.
	Basis m = transposed();
	m.orthonormalize();
	real_t det = m.determinant();
	if (det < 0) {
		// Ensure that the determinant is 1, such that result is a proper rotation matrix which can be represented by Euler angles.
		m.scale(Vector3(-1, -1, -1));
	}

	m.get_axis_angle(p_axis, p_angle);
	p_angle = -p_angle;
#else
	godot_basis_get_rotation_axis_angle_local(this, &p_axis, &p_angle);
#endif
}

Vector3 Basis::get_euler(EulerOrder p_order) const {
	ERR_FAIL_COND_V_MSG(static_cast<int32_t>(p_order) < 0 || static_cast<int32_t>(p_order) > 5, Vector3(), "Invalid parameter for get_euler(order)");
	Vector3 out;
	godot_basis_get_euler(this, static_cast<int32_t>(p_order), &out);
	return out;
}

void Basis::set_euler(const Vector3 &p_euler, EulerOrder p_order) {
	ERR_FAIL_COND_MSG(static_cast<int32_t>(p_order) < 0 || static_cast<int32_t>(p_order) > 5, "Invalid Euler order parameter.");
	godot_basis_set_euler(this, &p_euler, static_cast<int32_t>(p_order));
}

bool Basis::is_equal_approx(const Basis &p_basis) const {
	return godot_basis_is_equal_approx(this, &p_basis);
}

bool Basis::is_same(const Basis &p_basis) const {
	return godot_basis_is_same(this, &p_basis);
}

bool Basis::is_finite() const {
	return godot_basis_is_finite(this);
}

Basis::operator String() const {
	return "[X: " + get_column(0).operator String() +
			", Y: " + get_column(1).operator String() +
			", Z: " + get_column(2).operator String() + "]";
}

Quaternion Basis::get_quaternion() const {
#ifdef MATH_CHECKS
	ERR_FAIL_COND_V_MSG(!is_rotation(), Quaternion(), "Basis " + operator String() + " must be normalized in order to be casted to a Quaternion. Use get_rotation_quaternion() or call orthonormalized() if the Basis contains linearly independent vectors.");
#endif
	Quaternion out;
	godot_basis_get_quaternion(this, &out);
	return out;
}

void Basis::get_axis_angle(Vector3 &r_axis, real_t &r_angle) const {
	godot_basis_get_axis_angle(this, &r_axis, &r_angle);
}

void Basis::set_quaternion(const Quaternion &p_quaternion) {
	godot_basis_set_quaternion(this, &p_quaternion);
}

void Basis::set_axis_angle(const Vector3 &p_axis, real_t p_angle) {
#ifdef MATH_CHECKS
	ERR_FAIL_COND_MSG(!p_axis.is_normalized(), "The axis Vector3 " + p_axis.operator String() + " must be normalized.");
#endif
	godot_basis_set_axis_angle(this, &p_axis, p_angle);
}

void Basis::set_axis_angle_scale(const Vector3 &p_axis, real_t p_angle, const Vector3 &p_scale) {
	_set_diagonal(p_scale);
	rotate(p_axis, p_angle);
}

void Basis::set_euler_scale(const Vector3 &p_euler, const Vector3 &p_scale, EulerOrder p_order) {
	_set_diagonal(p_scale);
	rotate(p_euler, p_order);
}

void Basis::set_quaternion_scale(const Quaternion &p_quaternion, const Vector3 &p_scale) {
	_set_diagonal(p_scale);
	rotate(p_quaternion);
}

// This also sets the non-diagonal elements to 0, which is misleading from the
// name, so we want this method to be private. Use `from_scale` externally.
void Basis::_set_diagonal(const Vector3 &p_diag) {
	rows[0][0] = p_diag.x;
	rows[0][1] = 0;
	rows[0][2] = 0;

	rows[1][0] = 0;
	rows[1][1] = p_diag.y;
	rows[1][2] = 0;

	rows[2][0] = 0;
	rows[2][1] = 0;
	rows[2][2] = p_diag.z;
}

Basis Basis::lerp(const Basis &p_to, real_t p_weight) const {
	Basis out;
	godot_basis_lerp(this, &p_to, p_weight, &out);
	return out;
}

Basis Basis::slerp(const Basis &p_to, real_t p_weight) const {
#ifndef MATH_CHECKS
	Basis out;
	godot_basis_slerp(this, &p_to, p_weight, &out);
	return out;
#else
	//consider scale
	Quaternion from(*this);
	Quaternion to(p_to);

	Basis b(from.slerp(to, p_weight));
	b.rows[0] *= Math::lerp(rows[0].length(), p_to.rows[0].length(), p_weight);
	b.rows[1] *= Math::lerp(rows[1].length(), p_to.rows[1].length(), p_weight);
	b.rows[2] *= Math::lerp(rows[2].length(), p_to.rows[2].length(), p_weight);

	return b;
#endif
}

void Basis::rotate_sh(real_t *p_values) {
	godot_basis_rotate_sh(this, p_values);
}

Basis Basis::looking_at(const Vector3 &p_target, const Vector3 &p_up, bool p_use_model_front) {
#ifdef MATH_CHECKS
	ERR_FAIL_COND_V_MSG(p_target.is_zero_approx(), Basis(), "The target vector can't be zero.");
	ERR_FAIL_COND_V_MSG(p_up.is_zero_approx(), Basis(), "The up vector can't be zero.");
#endif
	Basis out;
	if (godot_basis_looking_at(&p_target, &p_up, p_use_model_front, &out)) {
		WARN_PRINT("Target and up vectors are colinear. This is not advised as it may cause unwanted rotation around local Z axis.");
		ERR_FAIL_COND_V_MSG(p_up.is_zero_approx(), out, "The Vector3 must not be zero.");
	}
	return out;
}

static_assert(sizeof(Basis) == 9 * sizeof(real_t));
static_assert(alignof(Basis) == alignof(real_t));
static_assert(offsetof(Basis, rows) == 0);

static_assert(sizeof(Vector3) == 3 * sizeof(real_t));
static_assert(alignof(Vector3) == alignof(real_t));
static_assert(offsetof(Vector3, x) == 0);
static_assert(offsetof(Vector3, y) == sizeof(real_t));
static_assert(offsetof(Vector3, z) == 2 * sizeof(real_t));

static_assert(static_cast<int32_t>(EulerOrder::XYZ) == 0);
static_assert(static_cast<int32_t>(EulerOrder::XZY) == 1);
static_assert(static_cast<int32_t>(EulerOrder::YXZ) == 2);
static_assert(static_cast<int32_t>(EulerOrder::YZX) == 3);
static_assert(static_cast<int32_t>(EulerOrder::ZXY) == 4);
static_assert(static_cast<int32_t>(EulerOrder::ZYX) == 5);
