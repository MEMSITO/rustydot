/**************************************************************************/
/*  vector3i_binds.cpp                                                    */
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

#include "core/math/vector3.h"
#include "core/math/vector3i.h"
#include "core/string/ustring.h"

Vector3i::Axis Vector3i::min_axis_index() const {
	return static_cast<Vector3i::Axis>(godot_vector3i_min_axis_index(this));
}
Vector3i::Axis Vector3i::max_axis_index() const {
	return static_cast<Vector3i::Axis>(godot_vector3i_max_axis_index(this));
}
Vector3i Vector3i::clamp(const Vector3i &p_min, const Vector3i &p_max) const {
	Vector3i out;
	godot_vector3i_clamp(this, &p_min, &p_max, &out);
	return out;
}
Vector3i Vector3i::clampi(int32_t p_min, int32_t p_max) const {
	Vector3i out;
	godot_vector3i_clampi(this, p_min, p_max, &out);
	return out;
}
Vector3i Vector3i::snapped(const Vector3i &p_step) const {
	Vector3i out;
	godot_vector3i_snapped(this, &p_step, &out);
	return out;
}
Vector3i Vector3i::snappedi(int32_t p_step) const {
	Vector3i out;
	godot_vector3i_snappedi(this, p_step, &out);
	return out;
}

// These conversions depend on Godot's String and Vector3 C++ types, so they remain here.
Vector3i::operator String() const {
	return "(" + itos(x) + ", " + itos(y) + ", " + itos(z) + ")";
}

Vector3i::operator Vector3() const {
	return Vector3(x, y, z);
}
