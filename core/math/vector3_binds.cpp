/**************************************************************************/
/*  vector3_binds.cpp                                                     */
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
#include "core/math/vector2.h"
#include "core/math/vector3.h"
#include "core/math/vector3i.h"
#include "core/string/ustring.h"

// These depend on Basis, which is still a C++ type, so they remain here.
void Vector3::rotate(const Vector3 &p_axis, real_t p_angle) {
	*this = Basis(p_axis, p_angle).xform(*this);
}

Vector3 Vector3::rotated(const Vector3 &p_axis, real_t p_angle) const {
	Vector3 r = *this;
	r.rotate(p_axis, p_angle);
	return r;
}

Basis Vector3::outer(const Vector3 &p_with) const {
	Basis basis;
	basis.rows[0] = Vector3(x * p_with.x, x * p_with.y, x * p_with.z);
	basis.rows[1] = Vector3(y * p_with.x, y * p_with.y, y * p_with.z);
	basis.rows[2] = Vector3(z * p_with.x, z * p_with.y, z * p_with.z);
	return basis;
}

// Implemented in Rust.
Vector3 Vector3::snapped(const Vector3 &p_step) const {
	Vector3 out;
	godot_vector3_snapped(this, &p_step, &out);
	return out;
}
Vector3 Vector3::snappedf(real_t p_step) const {
	Vector3 out;
	godot_vector3_snappedf(this, p_step, &out);
	return out;
}
void Vector3::snap(const Vector3 &p_step) {
	*this = snapped(p_step);
}
void Vector3::snapf(real_t p_step) {
	*this = snappedf(p_step);
}
Vector3 Vector3::limit_length(real_t p_len) const {
	Vector3 out;
	godot_vector3_limit_length(this, p_len, &out);
	return out;
}
Vector3 Vector3::move_toward(const Vector3 &p_to, real_t p_delta) const {
	Vector3 out;
	godot_vector3_move_toward(this, &p_to, p_delta, &out);
	return out;
}

Vector2 Vector3::octahedron_encode() const {
	Vector2 out;
	godot_vector3_octahedron_encode(this, &out);
	return out;
}
Vector3 Vector3::octahedron_decode(const Vector2 &p_oct) {
	Vector3 out;
	godot_vector3_octahedron_decode(&p_oct, &out);
	return out;
}
Vector2 Vector3::octahedron_tangent_encode(float p_sign) const {
	Vector2 out;
	godot_vector3_octahedron_tangent_encode(this, p_sign, &out);
	return out;
}
Vector3 Vector3::octahedron_tangent_decode(const Vector2 &p_oct, float *r_sign) {
	Vector3 out;
	godot_vector3_octahedron_tangent_decode(&p_oct, r_sign, &out);
	return out;
}

bool Vector3::is_equal_approx(const Vector3 &p_v) const {
	return godot_vector3_is_equal_approx(this, &p_v);
}
bool Vector3::is_same(const Vector3 &p_v) const {
	return godot_vector3_is_same(this, &p_v);
}
bool Vector3::is_zero_approx() const {
	return godot_vector3_is_zero_approx(this);
}
bool Vector3::is_finite() const {
	return godot_vector3_is_finite(this);
}

// These conversions depend on Godot's String and Vector3i C++ types, so they remain here.
Vector3::operator String() const {
	return "(" + String::num_real(x, true) + ", " + String::num_real(y, true) + ", " + String::num_real(z, true) + ")";
}

Vector3::operator Vector3i() const {
	return Vector3i(x, y, z);
}
