/**************************************************************************/
/*  transform_2d_binds.cpp                                                */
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

#include "core/math/transform_2d.h"
#include "core/string/ustring.h"

#include <cstddef>
#include <type_traits>

static_assert(std::is_standard_layout_v<Transform2D>);
static_assert(std::is_trivially_copyable_v<Transform2D>);

static_assert(sizeof(Transform2D) == 6 * sizeof(real_t), "Transform2D ABI mismatch with Rust");
static_assert(alignof(Transform2D) == alignof(real_t), "Transform2D alignment mismatch");
static_assert(offsetof(Transform2D, columns) == 0);

void Transform2D::invert() {
	godot_transform_2d_invert(this);
}

void Transform2D::affine_invert() {
#ifdef MATH_CHECKS
	ERR_FAIL_COND(determinant() == 0);
#endif
	godot_transform_2d_affine_invert(this);
}

void Transform2D::orthonormalize() {
	godot_transform_2d_orthonormalize(this);
}

Transform2D Transform2D::inverse() const {
	Transform2D out;
	godot_transform_2d_inverse(this, &out);
	return out;
}

Transform2D Transform2D::affine_inverse() const {
	Transform2D out = *this;
	out.affine_invert();
	return out;
}

Transform2D Transform2D::orthonormalized() const {
	Transform2D out;
	godot_transform_2d_orthonormalized(this, &out);
	return out;
}

real_t Transform2D::get_skew() const {
	return godot_transform_2d_get_skew(this);
}

real_t Transform2D::get_rotation() const {
	return godot_transform_2d_get_rotation(this);
}

real_t Transform2D::determinant() const {
	return godot_transform_2d_determinant(this);
}

bool Transform2D::is_conformal() const {
	return godot_transform_2d_is_conformal(this);
}

bool Transform2D::is_finite() const {
	return godot_transform_2d_is_finite(this);
}

bool Transform2D::is_equal_approx(const Transform2D &other) const {
	return godot_transform_2d_is_equal_approx(this, &other);
}

bool Transform2D::is_same(const Transform2D &other) const {
	return godot_transform_2d_is_same(this, &other);
}

Vector2 Transform2D::get_scale() const {
	Vector2 out;
	godot_transform_2d_get_scale(this, &out);
	return out;
}

void Transform2D::set_rotation(real_t angle) {
	godot_transform_2d_set_rotation(this, angle);
}

void Transform2D::set_skew(real_t angle) {
	godot_transform_2d_set_skew(this, angle);
}

void Transform2D::rotate(real_t angle) {
	godot_transform_2d_rotate(this, angle);
}

void Transform2D::set_scale(const Vector2 &value) {
	godot_transform_2d_set_scale(this, &value);
}

void Transform2D::scale(const Vector2 &value) {
	godot_transform_2d_scale(this, &value);
}

void Transform2D::scale_basis(const Vector2 &value) {
	godot_transform_2d_scale_basis(this, &value);
}

void Transform2D::translate_local(const Vector2 &value) {
	godot_transform_2d_translate_local(this, &value);
}

void Transform2D::translate_local(real_t x, real_t y) {
	translate_local(Vector2(x, y));
}

Transform2D Transform2D::scaled(const Vector2 &value) const {
	Transform2D out;
	godot_transform_2d_scaled(this, &value, &out);
	return out;
}

Transform2D Transform2D::scaled_local(const Vector2 &value) const {
	Transform2D out;
	godot_transform_2d_scaled_local(this, &value, &out);
	return out;
}

Transform2D Transform2D::translated(const Vector2 &value) const {
	Transform2D out;
	godot_transform_2d_translated(this, &value, &out);
	return out;
}

Transform2D Transform2D::translated_local(const Vector2 &value) const {
	Transform2D out;
	godot_transform_2d_translated_local(this, &value, &out);
	return out;
}

Transform2D Transform2D::looking_at(const Vector2 &value) const {
#ifdef MATH_CHECKS
	if (determinant() == 0) {
		Transform2D result(get_rotation(), get_origin());
		Vector2 target_position = affine_inverse().xform(value);
		result.set_rotation(result.get_rotation() + (target_position * get_scale()).angle());
		return result;
	}
#endif
	Transform2D out;
	godot_transform_2d_looking_at(this, &value, &out);
	return out;
}

Transform2D Transform2D::rotated(real_t angle) const {
	Transform2D out;
	godot_transform_2d_rotated(this, angle, &out);
	return out;
}

Transform2D Transform2D::rotated_local(real_t angle) const {
	Transform2D out;
	godot_transform_2d_rotated_local(this, angle, &out);
	return out;
}

Transform2D Transform2D::untranslated() const {
	Transform2D out;
	godot_transform_2d_untranslated(this, &out);
	return out;
}

Transform2D Transform2D::operator*(const Transform2D &other) const {
	Transform2D out;
	godot_transform_2d_multiply(this, &other, &out);
	return out;
}

void Transform2D::operator*=(const Transform2D &other) {
	*this = *this * other;
}

Transform2D Transform2D::interpolate_with(const Transform2D &other, real_t weight) const {
	Transform2D out;
	godot_transform_2d_interpolate_with(this, &other, weight, &out);
	return out;
}

Transform2D::Transform2D(real_t rotation, const Vector2 &position) {
	godot_transform_2d_from_rotation(rotation, &position, this);
}

Transform2D::Transform2D(real_t rotation, const Vector2 &scale, real_t skew, const Vector2 &position) {
	godot_transform_2d_from_components(rotation, &scale, skew, &position, this);
}

Rect2 Transform2D::xform(const Rect2 &rect) const {
	Rect2 out;
	godot_transform_2d_xform_rect(this, &rect, &out);
	return out;
}

Vector<Vector2> Transform2D::xform(const Vector<Vector2> &points) const {
	Vector<Vector2> out;
	out.resize(points.size());
	if (!points.is_empty()) {
		ERR_FAIL_COND_V(out.size() != points.size(), out);
		godot_transform_2d_xform_array(this, points.ptr(), static_cast<size_t>(points.size()), out.ptrw());
	}
	return out;
}

Rect2 Transform2D::xform_inv(const Rect2 &rect) const {
	Rect2 out;
	godot_transform_2d_xform_rect_inv(this, &rect, &out);
	return out;
}

Vector<Vector2> Transform2D::xform_inv(const Vector<Vector2> &points) const {
	Vector<Vector2> out;
	out.resize(points.size());
	if (!points.is_empty()) {
		ERR_FAIL_COND_V(out.size() != points.size(), out);
		godot_transform_2d_xform_inv_array(this, points.ptr(), static_cast<size_t>(points.size()), out.ptrw());
	}
	return out;
}

Transform2D::operator String() const {
	return "[X: " + columns[0].operator String() +
			", Y: " + columns[1].operator String() +
			", O: " + columns[2].operator String() + "]";
}
