/**************************************************************************/
/*  vector4i_binds.cpp                                                    */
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

#include "core/math/vector4.h"
#include "core/math/vector4i.h"
#include "core/string/ustring.h"

Vector4i::Axis Vector4i::min_axis_index() const {
	return static_cast<Vector4i::Axis>(godot_vector4i_min_axis_index(this));
}
Vector4i::Axis Vector4i::max_axis_index() const {
	return static_cast<Vector4i::Axis>(godot_vector4i_max_axis_index(this));
}
Vector4i Vector4i::clamp(const Vector4i &p_min, const Vector4i &p_max) const {
	Vector4i out;
	godot_vector4i_clamp(this, &p_min, &p_max, &out);
	return out;
}
Vector4i Vector4i::clampi(int32_t p_min, int32_t p_max) const {
	Vector4i out;
	godot_vector4i_clampi(this, p_min, p_max, &out);
	return out;
}
Vector4i Vector4i::snapped(const Vector4i &p_step) const {
	Vector4i out;
	godot_vector4i_snapped(this, &p_step, &out);
	return out;
}
Vector4i Vector4i::snappedi(int32_t p_step) const {
	Vector4i out;
	godot_vector4i_snappedi(this, p_step, &out);
	return out;
}

// These conversions depend on Godot's String and Vector4 C++ types, so they remain here.
Vector4i::operator String() const {
	return "(" + itos(x) + ", " + itos(y) + ", " + itos(z) + ", " + itos(w) + ")";
}

Vector4i::operator Vector4() const {
	return Vector4(x, y, z, w);
}
