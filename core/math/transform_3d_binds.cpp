/**************************************************************************/
/*  transform_3d_binds.cpp                                                */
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

#include "core/math/transform_3d.h"
#include "core/string/ustring.h"

#include <cstddef>

extern "C" {
void godot_transform3d_inverse(const Transform3D *a, Transform3D *out);
void godot_transform3d_affine_inverse(const Transform3D *a, Transform3D *out);
void godot_transform3d_orthonormalized(const Transform3D *a, Transform3D *out);
void godot_transform3d_orthogonalized(const Transform3D *a, Transform3D *out);
void godot_transform3d_rotated(const Transform3D *a, const Vector3 *axis, real_t angle, Transform3D *out);
void godot_transform3d_rotated_local(const Transform3D *a, const Vector3 *axis, real_t angle, Transform3D *out);
void godot_transform3d_rotated_basis(const Transform3D *a, const Vector3 *axis, real_t angle, Transform3D *out);
void godot_transform3d_scaled(const Transform3D *a, const Vector3 *v, Transform3D *out);
void godot_transform3d_scaled_local(const Transform3D *a, const Vector3 *v, Transform3D *out);
void godot_transform3d_scaled_basis(const Transform3D *a, const Vector3 *v, Transform3D *out);
void godot_transform3d_translated(const Transform3D *a, const Vector3 *v, Transform3D *out);
void godot_transform3d_translated_local(const Transform3D *a, const Vector3 *v, Transform3D *out);
bool godot_transform3d_is_equal_approx(const Transform3D *a, const Transform3D *b);
bool godot_transform3d_is_same(const Transform3D *a, const Transform3D *b);
bool godot_transform3d_is_finite(const Transform3D *a);
void godot_transform3d_mul(const Transform3D *a, const Transform3D *b, Transform3D *out);
void godot_transform3d_inverse_xform(const Transform3D *a, const Transform3D *b, Transform3D *out);
void godot_transform3d_interpolate_with(const Transform3D *a, const Transform3D *b, real_t t, Transform3D *out);
void godot_transform3d_xform_aabb(const Transform3D *a, const AABB *b, AABB *out);
void godot_transform3d_xform_inv_aabb(const Transform3D *a, const AABB *b, AABB *out);
void godot_transform3d_xform_plane_fast(const Transform3D *a, const Plane *p, const Basis *b, Plane *out);
void godot_transform3d_xform_array(const Transform3D *a, const Vector3 *input, Vector3 *out, size_t len, bool inverse);
}

static_assert(sizeof(Transform3D) == 12 * sizeof(real_t));
static_assert(alignof(Transform3D) == alignof(real_t));
static_assert(offsetof(Transform3D, basis) == 0);
static_assert(offsetof(Transform3D, origin) == 9 * sizeof(real_t));

void Transform3D::affine_invert() {
#ifdef MATH_CHECKS
	basis.invert();
	origin = basis.xform(-origin);
#else
	Transform3D out;
	godot_transform3d_affine_inverse(this, &out);
	*this = out;
#endif
}

Transform3D Transform3D::affine_inverse() const {
#ifdef MATH_CHECKS
	Transform3D ret = *this;
	ret.affine_invert();
	return ret;
#else
	Transform3D out;
	godot_transform3d_affine_inverse(this, &out);
	return out;
#endif
}

void Transform3D::invert() {
	Transform3D out;
	godot_transform3d_inverse(this, &out);
	*this = out;
}

Transform3D Transform3D::inverse() const {
	Transform3D out;
	godot_transform3d_inverse(this, &out);
	return out;
}

void Transform3D::rotate(const Vector3 &p_axis, real_t p_angle) {
#ifdef MATH_CHECKS
	*this = rotated(p_axis, p_angle);
#else
	Transform3D out;
	godot_transform3d_rotated(this, &p_axis, p_angle, &out);
	*this = out;
#endif
}

Transform3D Transform3D::rotated(const Vector3 &p_axis, real_t p_angle) const {
#ifdef MATH_CHECKS
	// Equivalent to left multiplication
	Basis p_basis(p_axis, p_angle);
	return Transform3D(p_basis * basis, p_basis.xform(origin));
#else
	Transform3D out;
	godot_transform3d_rotated(this, &p_axis, p_angle, &out);
	return out;
#endif
}

Transform3D Transform3D::rotated_local(const Vector3 &p_axis, real_t p_angle) const {
#ifdef MATH_CHECKS
	// Equivalent to right multiplication
	Basis p_basis(p_axis, p_angle);
	return Transform3D(basis * p_basis, origin);
#else
	Transform3D out;
	godot_transform3d_rotated_local(this, &p_axis, p_angle, &out);
	return out;
#endif
}

void Transform3D::rotate_basis(const Vector3 &p_axis, real_t p_angle) {
#ifdef MATH_CHECKS
	basis.rotate(p_axis, p_angle);
#else
	Transform3D out;
	godot_transform3d_rotated_basis(this, &p_axis, p_angle, &out);
	*this = out;
#endif
}

Transform3D Transform3D::looking_at(const Vector3 &p_target, const Vector3 &p_up, bool p_use_model_front) const {
#ifdef MATH_CHECKS
	ERR_FAIL_COND_V_MSG(origin.is_equal_approx(p_target), Transform3D(), "The transform's origin and target can't be equal.");
#endif
	Transform3D t = *this;
	t.basis = Basis::looking_at(p_target - origin, p_up, p_use_model_front);
	return t;
}

void Transform3D::set_look_at(const Vector3 &p_eye, const Vector3 &p_target, const Vector3 &p_up, bool p_use_model_front) {
#ifdef MATH_CHECKS
	ERR_FAIL_COND_MSG(p_eye.is_equal_approx(p_target), "The eye and target vectors can't be equal.");
#endif
	basis = Basis::looking_at(p_target - p_eye, p_up, p_use_model_front);
	origin = p_eye;
}

Transform3D Transform3D::interpolate_with(const Transform3D &p_transform, real_t p_c) const {
#ifdef MATH_CHECKS
	Transform3D interp;

	Vector3 src_scale = basis.get_scale();
	Quaternion src_rot = basis.get_rotation_quaternion();
	Vector3 src_loc = origin;

	Vector3 dst_scale = p_transform.basis.get_scale();
	Quaternion dst_rot = p_transform.basis.get_rotation_quaternion();
	Vector3 dst_loc = p_transform.origin;

	interp.basis.set_quaternion_scale(src_rot.slerp(dst_rot, p_c).normalized(), src_scale.lerp(dst_scale, p_c));
	interp.origin = src_loc.lerp(dst_loc, p_c);

	return interp;
#else
	Transform3D out;
	godot_transform3d_interpolate_with(this, &p_transform, p_c, &out);
	return out;
#endif
}

void Transform3D::scale(const Vector3 &p_scale) {
	Transform3D out;
	godot_transform3d_scaled(this, &p_scale, &out);
	*this = out;
}

Transform3D Transform3D::scaled(const Vector3 &p_scale) const {
	Transform3D out;
	godot_transform3d_scaled(this, &p_scale, &out);
	return out;
}

Transform3D Transform3D::scaled_local(const Vector3 &p_scale) const {
	Transform3D out;
	godot_transform3d_scaled_local(this, &p_scale, &out);
	return out;
}

void Transform3D::scale_basis(const Vector3 &p_scale) {
	Transform3D out;
	godot_transform3d_scaled_basis(this, &p_scale, &out);
	*this = out;
}

void Transform3D::translate_local(real_t p_tx, real_t p_ty, real_t p_tz) {
	translate_local(Vector3(p_tx, p_ty, p_tz));
}

void Transform3D::translate_local(const Vector3 &p_translation) {
	Transform3D out;
	godot_transform3d_translated_local(this, &p_translation, &out);
	*this = out;
}

Transform3D Transform3D::translated(const Vector3 &p_translation) const {
	Transform3D out;
	godot_transform3d_translated(this, &p_translation, &out);
	return out;
}

Transform3D Transform3D::translated_local(const Vector3 &p_translation) const {
	Transform3D out;
	godot_transform3d_translated_local(this, &p_translation, &out);
	return out;
}

void Transform3D::orthonormalize() {
#ifdef MATH_CHECKS
	// Orthonormalizable check is done in Basis class below.
	basis.orthonormalize();
#else
	Transform3D out;
	godot_transform3d_orthonormalized(this, &out);
	*this = out;
#endif
}

Transform3D Transform3D::orthonormalized() const {
#ifdef MATH_CHECKS
	Transform3D _copy = *this;
	_copy.orthonormalize();
	return _copy;
#else
	Transform3D out;
	godot_transform3d_orthonormalized(this, &out);
	return out;
#endif
}

void Transform3D::orthogonalize() {
#ifdef MATH_CHECKS
	basis.orthogonalize();
#else
	Transform3D out;
	godot_transform3d_orthogonalized(this, &out);
	*this = out;
#endif
}

Transform3D Transform3D::orthogonalized() const {
#ifdef MATH_CHECKS
	Transform3D _copy = *this;
	_copy.orthogonalize();
	return _copy;
#else
	Transform3D out;
	godot_transform3d_orthogonalized(this, &out);
	return out;
#endif
}

bool Transform3D::is_equal_approx(const Transform3D &p_transform) const {
	return godot_transform3d_is_equal_approx(this, &p_transform);
}

bool Transform3D::is_same(const Transform3D &p_transform) const {
	return godot_transform3d_is_same(this, &p_transform);
}

bool Transform3D::is_finite() const {
	return godot_transform3d_is_finite(this);
}

void Transform3D::operator*=(const Transform3D &p_transform) {
	Transform3D out;
	godot_transform3d_mul(this, &p_transform, &out);
	*this = out;
}

Transform3D Transform3D::operator*(const Transform3D &p_transform) const {
	Transform3D out;
	godot_transform3d_mul(this, &p_transform, &out);
	return out;
}

Transform3D::operator String() const {
	return "[X: " + basis.get_column(0).operator String() +
			", Y: " + basis.get_column(1).operator String() +
			", Z: " + basis.get_column(2).operator String() +
			", O: " + origin.operator String() + "]";
}

AABB Transform3D::xform(const AABB &p_aabb) const {
	AABB out;
	godot_transform3d_xform_aabb(this, &p_aabb, &out);
	return out;
}

AABB Transform3D::xform_inv(const AABB &p_aabb) const {
#ifdef MATH_CHECKS
	/* define vertices */
	Vector3 vertices[8] = {
		Vector3(p_aabb.position.x + p_aabb.size.x, p_aabb.position.y + p_aabb.size.y, p_aabb.position.z + p_aabb.size.z),
		Vector3(p_aabb.position.x + p_aabb.size.x, p_aabb.position.y + p_aabb.size.y, p_aabb.position.z),
		Vector3(p_aabb.position.x + p_aabb.size.x, p_aabb.position.y, p_aabb.position.z + p_aabb.size.z),
		Vector3(p_aabb.position.x + p_aabb.size.x, p_aabb.position.y, p_aabb.position.z),
		Vector3(p_aabb.position.x, p_aabb.position.y + p_aabb.size.y, p_aabb.position.z + p_aabb.size.z),
		Vector3(p_aabb.position.x, p_aabb.position.y + p_aabb.size.y, p_aabb.position.z),
		Vector3(p_aabb.position.x, p_aabb.position.y, p_aabb.position.z + p_aabb.size.z),
		Vector3(p_aabb.position.x, p_aabb.position.y, p_aabb.position.z)
	};

	AABB ret;

	ret.position = xform_inv(vertices[0]);

	for (int i = 1; i < 8; i++) {
		ret.expand_to(xform_inv(vertices[i]));
	}

	return ret;
#else
	AABB out;
	godot_transform3d_xform_inv_aabb(this, &p_aabb, &out);
	return out;
#endif
}

Plane Transform3D::xform_fast(const Plane &p_plane, const Basis &p_basis_inverse_transpose) const {
#ifdef MATH_CHECKS
	// Transform a single point on the plane.
	Vector3 point = p_plane.normal * p_plane.d;
	point = xform(point);

	// Use inverse transpose for correct normals with non-uniform scaling.
	Vector3 normal = p_basis_inverse_transpose.xform(p_plane.normal);
	normal.normalize();

	real_t d = normal.dot(point);
	return Plane(normal, d);
#else
	Plane out;
	godot_transform3d_xform_plane_fast(this, &p_plane, &p_basis_inverse_transpose, &out);
	return out;
#endif
}

Plane Transform3D::xform_inv_fast(const Plane &p_plane, const Transform3D &p_inverse, const Basis &p_basis_transpose) {
#ifdef MATH_CHECKS
	// Transform a single point on the plane.
	Vector3 point = p_plane.normal * p_plane.d;
	point = p_inverse.xform(point);

	// Note that instead of precalculating the transpose, an alternative
	// would be to use the transpose for the basis transform.
	// However that would be less SIMD friendly (requiring a swizzle).
	// So the cost is one extra precalced value in the calling code.
	// This is probably worth it, as this could be used in bottleneck areas. And
	// where it is not a bottleneck, the non-fast method is fine.

	// Use transpose for correct normals with non-uniform scaling.
	Vector3 normal = p_basis_transpose.xform(p_plane.normal);
	normal.normalize();

	real_t d = normal.dot(point);
	return Plane(normal, d);
#else
	Plane out;
	godot_transform3d_xform_plane_fast(&p_inverse, &p_plane, &p_basis_transpose, &out);
	return out;
#endif
}

Vector<Vector3> Transform3D::xform(const Vector<Vector3> &p_array) const {
	Vector<Vector3> array;
	if (p_array.is_empty()) {
		return array;
	}
	ERR_FAIL_COND_V(array.resize(p_array.size()) != OK, Vector<Vector3>());
	godot_transform3d_xform_array(this, p_array.ptr(), array.ptrw(), p_array.size(), false);
	return array;
}

Vector<Vector3> Transform3D::xform_inv(const Vector<Vector3> &p_array) const {
	Vector<Vector3> array;
	if (p_array.is_empty()) {
		return array;
	}
	ERR_FAIL_COND_V(array.resize(p_array.size()) != OK, Vector<Vector3>());
	godot_transform3d_xform_array(this, p_array.ptr(), array.ptrw(), p_array.size(), true);
	return array;
}

Transform3D Transform3D::inverse_xform(const Transform3D &p_transform) const {
	Transform3D out;
	godot_transform3d_inverse_xform(this, &p_transform, &out);
	return out;
}
