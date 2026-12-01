/**************************************************************************/
/*  math_fieldwise_binds.cpp                                              */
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

#ifdef DEBUG_ENABLED

#include "core/math/math_fieldwise.h"

static_assert(sizeof(char32_t) == sizeof(uint32_t));
static_assert(alignof(char32_t) == alignof(uint32_t));
extern "C" {
void godot_fieldwise_assign_real(uint32_t kind, const char32_t *field, size_t len, const real_t *const *sources, real_t *const *targets, size_t count);
void godot_fieldwise_assign_i32(uint32_t kind, const char32_t *field, size_t len, const int32_t *const *sources, int32_t *const *targets, size_t count);
}
Variant fieldwise_assign(const Variant &p_target, const Variant &p_source, const String &p_field) {
	ERR_FAIL_COND_V(p_target.get_type() != p_source.get_type(), p_target);
	switch (p_source.get_type()) {
		case Variant::VECTOR2: {
			Vector2 source = p_source;
			Vector2 target = p_target;
			const real_t *sources[] = { &source.x, &source.y };
			real_t *targets[] = { &target.x, &target.y };
			godot_fieldwise_assign_real(0, p_field.ptr(), p_field.length(), sources, targets, 2);
			return target;
		}
		case Variant::VECTOR2I: {
			Vector2i source = p_source;
			Vector2i target = p_target;
			const int32_t *sources[] = { &source.x, &source.y };
			int32_t *targets[] = { &target.x, &target.y };
			godot_fieldwise_assign_i32(1, p_field.ptr(), p_field.length(), sources, targets, 2);
			return target;
		}
		case Variant::RECT2: {
			Rect2 source = p_source;
			Rect2 target = p_target;
			const real_t *sources[] = { &source.position.x, &source.position.y, &source.size.x, &source.size.y };
			real_t *targets[] = { &target.position.x, &target.position.y, &target.size.x, &target.size.y };
			godot_fieldwise_assign_real(2, p_field.ptr(), p_field.length(), sources, targets, 4);
			return target;
		}
		case Variant::RECT2I: {
			Rect2i source = p_source;
			Rect2i target = p_target;
			const int32_t *sources[] = { &source.position.x, &source.position.y, &source.size.x, &source.size.y };
			int32_t *targets[] = { &target.position.x, &target.position.y, &target.size.x, &target.size.y };
			godot_fieldwise_assign_i32(3, p_field.ptr(), p_field.length(), sources, targets, 4);
			return target;
		}
		case Variant::VECTOR3: {
			Vector3 source = p_source;
			Vector3 target = p_target;
			const real_t *sources[] = { &source.x, &source.y, &source.z };
			real_t *targets[] = { &target.x, &target.y, &target.z };
			godot_fieldwise_assign_real(4, p_field.ptr(), p_field.length(), sources, targets, 3);
			return target;
		}
		case Variant::VECTOR3I: {
			Vector3i source = p_source;
			Vector3i target = p_target;
			const int32_t *sources[] = { &source.x, &source.y, &source.z };
			int32_t *targets[] = { &target.x, &target.y, &target.z };
			godot_fieldwise_assign_i32(5, p_field.ptr(), p_field.length(), sources, targets, 3);
			return target;
		}
		case Variant::VECTOR4: {
			Vector4 source = p_source;
			Vector4 target = p_target;
			const real_t *sources[] = { &source.x, &source.y, &source.z, &source.w };
			real_t *targets[] = { &target.x, &target.y, &target.z, &target.w };
			godot_fieldwise_assign_real(6, p_field.ptr(), p_field.length(), sources, targets, 4);
			return target;
		}
		case Variant::VECTOR4I: {
			Vector4i source = p_source;
			Vector4i target = p_target;
			const int32_t *sources[] = { &source.x, &source.y, &source.z, &source.w };
			int32_t *targets[] = { &target.x, &target.y, &target.z, &target.w };
			godot_fieldwise_assign_i32(7, p_field.ptr(), p_field.length(), sources, targets, 4);
			return target;
		}
		case Variant::PLANE: {
			Plane source = p_source;
			Plane target = p_target;
			const real_t *sources[] = { &source.normal.x, &source.normal.y, &source.normal.z, &source.d };
			real_t *targets[] = { &target.normal.x, &target.normal.y, &target.normal.z, &target.d };
			godot_fieldwise_assign_real(8, p_field.ptr(), p_field.length(), sources, targets, 4);
			return target;
		}
		case Variant::QUATERNION: {
			Quaternion source = p_source;
			Quaternion target = p_target;
			const real_t *sources[] = { &source.x, &source.y, &source.z, &source.w };
			real_t *targets[] = { &target.x, &target.y, &target.z, &target.w };
			godot_fieldwise_assign_real(9, p_field.ptr(), p_field.length(), sources, targets, 4);
			return target;
		}
		case Variant::AABB: {
			AABB source = p_source;
			AABB target = p_target;
			const real_t *sources[] = { &source.position.x, &source.position.y, &source.position.z, &source.size.x, &source.size.y, &source.size.z };
			real_t *targets[] = { &target.position.x, &target.position.y, &target.position.z, &target.size.x, &target.size.y, &target.size.z };
			godot_fieldwise_assign_real(10, p_field.ptr(), p_field.length(), sources, targets, 6);
			return target;
		}
		case Variant::TRANSFORM2D: {
			Transform2D source = p_source;
			Transform2D target = p_target;
			const real_t *sources[] = { &source.columns[0][0], &source.columns[0][1], &source.columns[1][0], &source.columns[1][1], &source.columns[2][0], &source.columns[2][1] };
			real_t *targets[] = { &target.columns[0][0], &target.columns[0][1], &target.columns[1][0], &target.columns[1][1], &target.columns[2][0], &target.columns[2][1] };
			godot_fieldwise_assign_real(11, p_field.ptr(), p_field.length(), sources, targets, 6);
			return target;
		}
		case Variant::BASIS: {
			Basis source = p_source;
			Basis target = p_target;
			const real_t *sources[] = { &source.rows[0][0], &source.rows[0][1], &source.rows[0][2], &source.rows[1][0], &source.rows[1][1], &source.rows[1][2], &source.rows[2][0], &source.rows[2][1], &source.rows[2][2] };
			real_t *targets[] = { &target.rows[0][0], &target.rows[0][1], &target.rows[0][2], &target.rows[1][0], &target.rows[1][1], &target.rows[1][2], &target.rows[2][0], &target.rows[2][1], &target.rows[2][2] };
			godot_fieldwise_assign_real(12, p_field.ptr(), p_field.length(), sources, targets, 9);
			return target;
		}
		case Variant::TRANSFORM3D: {
			Transform3D source = p_source;
			Transform3D target = p_target;
			const real_t *sources[] = { &source.basis.rows[0][0], &source.basis.rows[0][1], &source.basis.rows[0][2], &source.basis.rows[1][0], &source.basis.rows[1][1], &source.basis.rows[1][2], &source.basis.rows[2][0], &source.basis.rows[2][1], &source.basis.rows[2][2], &source.origin.x, &source.origin.y, &source.origin.z };
			real_t *targets[] = { &target.basis.rows[0][0], &target.basis.rows[0][1], &target.basis.rows[0][2], &target.basis.rows[1][0], &target.basis.rows[1][1], &target.basis.rows[1][2], &target.basis.rows[2][0], &target.basis.rows[2][1], &target.basis.rows[2][2], &target.origin.x, &target.origin.y, &target.origin.z };
			godot_fieldwise_assign_real(13, p_field.ptr(), p_field.length(), sources, targets, 12);
			return target;
		}
		case Variant::PROJECTION: {
			Projection source = p_source;
			Projection target = p_target;
			const real_t *sources[] = { &source.columns[0].x, &source.columns[0].y, &source.columns[0].z, &source.columns[0].w, &source.columns[1].x, &source.columns[1].y, &source.columns[1].z, &source.columns[1].w, &source.columns[2].x, &source.columns[2].y, &source.columns[2].z, &source.columns[2].w, &source.columns[3].x, &source.columns[3].y, &source.columns[3].z, &source.columns[3].w };
			real_t *targets[] = { &target.columns[0].x, &target.columns[0].y, &target.columns[0].z, &target.columns[0].w, &target.columns[1].x, &target.columns[1].y, &target.columns[1].z, &target.columns[1].w, &target.columns[2].x, &target.columns[2].y, &target.columns[2].z, &target.columns[2].w, &target.columns[3].x, &target.columns[3].y, &target.columns[3].z, &target.columns[3].w };
			godot_fieldwise_assign_real(14, p_field.ptr(), p_field.length(), sources, targets, 16);
			return target;
		}
		default: {
			ERR_FAIL_V(p_target);
		}
	}
}
#endif // DEBUG_ENABLED
