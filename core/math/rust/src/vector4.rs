//**************************************************************************
//  vector4.rs
//**************************************************************************
//                         This file is part of:
//                             RUSTYDOT ENGINE
//                        https://godotengine.org
//**************************************************************************
// Copyright (c) 2026-present Rustydot Engine contributors
//                                          (see RUSTYDOT_AUTHORS.md)
// Copyright (c) 2014-present Godot Engine contributors (see AUTHORS.md).
// Copyright (c) 2007-2014 Juan Linietsky, Ariel Manzur.
//
// Permission is hereby granted, free of charge, to any person obtaining
// a copy of this software and associated documentation files (the
// "Software"), to deal in the Software without restriction, including
// without limitation the rights to use, copy, modify, merge, publish,
// distribute, sublicense, and/or sell copies of the Software, and to
// permit persons to whom the Software is furnished to do so, subject to
// the following conditions:
//
// The above copyright notice and this permission notice shall be
// included in all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
// EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
// MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
// IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
// CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
// TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
// SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
//**************************************************************************

use crate::aabb::{is_equal_approx_real, Real, CMP_EPSILON};
use crate::math_funcs;

const UNIT_EPSILON: Real = 0.00001;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vector4 {
    pub x: Real,
    pub y: Real,
    pub z: Real,
    pub w: Real,
}

const _: () = assert!(std::mem::size_of::<Vector4>() == 4 * std::mem::size_of::<Real>());

impl Vector4 {
    #[inline]
    pub const fn new(x: Real, y: Real, z: Real, w: Real) -> Self { Self { x, y, z, w } }

    #[inline]
    fn to_array(self) -> [Real; 4] { [self.x, self.y, self.z, self.w] }

    // Returns the Vector4::Axis value: 0 = X, 1 = Y, 2 = Z, 3 = W.
    // Ties resolve to the later axis, exactly like the C++ code (<=).
    pub fn min_axis_index(self) -> i32 {
        let a = self.to_array();
        let mut idx = 0usize;
        let mut val = a[0];
        for i in 1..4 {
            if a[i] <= val {
                idx = i;
                val = a[i];
            }
        }
        idx as i32
    }

    // Ties resolve to the earlier axis (strict >).
    pub fn max_axis_index(self) -> i32 {
        let a = self.to_array();
        let mut idx = 0usize;
        let mut val = a[0];
        for i in 1..4 {
            if a[i] > val {
                idx = i;
                val = a[i];
            }
        }
        idx as i32
    }

    #[inline]
    pub fn zero(&mut self) { self.x = 0.0; self.y = 0.0; self.z = 0.0; self.w = 0.0; }

    #[inline]
    pub fn dot(self, o: Self) -> Real { self.x * o.x + self.y * o.y + self.z * o.z + self.w * o.w }

    #[inline]
    pub fn length_squared(self) -> Real { self.dot(self) }

    #[inline]
    pub fn length(self) -> Real { self.length_squared().sqrt() }

    // Matches the C++ implementation: non-finite or zero-length vectors become (0, 0, 0, 0).
    #[inline]
    pub fn normalize(&mut self) {
        if !self.is_finite() { self.zero(); return; }
        let l2 = self.length_squared();
        if l2 == 0.0 {
            self.zero();
        } else {
            let l = l2.sqrt();
            self.x /= l;
            self.y /= l;
            self.z /= l;
            self.w /= l;
        }
    }

    #[inline]
    pub fn normalized(self) -> Self { let mut v = self; v.normalize(); v }

    // Math::is_equal_approx(a, b, tolerance): absolute tolerance, not relative.
    #[inline]
    pub fn is_normalized(self) -> bool {
        let l2 = self.length_squared();
        l2 == 1.0 || (l2 - 1.0).abs() < UNIT_EPSILON
    }

    #[inline]
    pub fn distance_squared_to(self, to: Self) -> Real { (to - self).length_squared() }

    #[inline]
    pub fn distance_to(self, to: Self) -> Real { (to - self).length() }

    #[inline]
    pub fn direction_to(self, to: Self) -> Self { (to - self).normalized() }

    #[inline]
    pub fn abs(self) -> Self { Self::new(self.x.abs(), self.y.abs(), self.z.abs(), self.w.abs()) }

    #[inline]
    pub fn sign(self) -> Self { Self::new(sign(self.x), sign(self.y), sign(self.z), sign(self.w)) }

    #[inline]
    pub fn floor(self) -> Self { Self::new(self.x.floor(), self.y.floor(), self.z.floor(), self.w.floor()) }

    #[inline]
    pub fn ceil(self) -> Self { Self::new(self.x.ceil(), self.y.ceil(), self.z.ceil(), self.w.ceil()) }

    #[inline]
    pub fn round(self) -> Self { Self::new(self.x.round(), self.y.round(), self.z.round(), self.w.round()) }

    #[inline]
    pub fn posmod(self, m: Real) -> Self {
        Self::new(fposmod(self.x, m), fposmod(self.y, m), fposmod(self.z, m), fposmod(self.w, m))
    }

    #[inline]
    pub fn posmodv(self, m: Self) -> Self {
        Self::new(fposmod(self.x, m.x), fposmod(self.y, m.y), fposmod(self.z, m.z), fposmod(self.w, m.w))
    }

    #[inline]
    pub fn snapped(self, step: Self) -> Self {
        Self::new(snapped(self.x, step.x), snapped(self.y, step.y), snapped(self.z, step.z), snapped(self.w, step.w))
    }

    #[inline]
    pub fn snappedf(self, step: Real) -> Self {
        Self::new(snapped(self.x, step), snapped(self.y, step), snapped(self.z, step), snapped(self.w, step))
    }

    #[inline]
    pub fn inverse(self) -> Self { Self::new(1.0 / self.x, 1.0 / self.y, 1.0 / self.z, 1.0 / self.w) }

    #[inline]
    pub fn clamp(self, min: Self, max: Self) -> Self {
        Self::new(
            clamp(self.x, min.x, max.x),
            clamp(self.y, min.y, max.y),
            clamp(self.z, min.z, max.z),
            clamp(self.w, min.w, max.w),
        )
    }

    #[inline]
    pub fn clampf(self, min: Real, max: Real) -> Self {
        Self::new(clamp(self.x, min, max), clamp(self.y, min, max), clamp(self.z, min, max), clamp(self.w, min, max))
    }

    #[inline]
    pub fn lerp(self, to: Self, weight: Real) -> Self {
        Self::new(
            math_funcs::lerp(self.x, to.x, weight),
            math_funcs::lerp(self.y, to.y, weight),
            math_funcs::lerp(self.z, to.z, weight),
            math_funcs::lerp(self.w, to.w, weight),
        )
    }

    #[inline]
    pub fn cubic_interpolate(self, b: Self, pre_a: Self, post_b: Self, weight: Real) -> Self {
        Self::new(
            math_funcs::cubic_interpolate(self.x, b.x, pre_a.x, post_b.x, weight),
            math_funcs::cubic_interpolate(self.y, b.y, pre_a.y, post_b.y, weight),
            math_funcs::cubic_interpolate(self.z, b.z, pre_a.z, post_b.z, weight),
            math_funcs::cubic_interpolate(self.w, b.w, pre_a.w, post_b.w, weight),
        )
    }

    #[inline]
    pub fn cubic_interpolate_in_time(
        self, b: Self, pre_a: Self, post_b: Self, weight: Real, b_t: Real, pre_a_t: Real, post_b_t: Real,
    ) -> Self {
        Self::new(
            math_funcs::cubic_interpolate_in_time(self.x, b.x, pre_a.x, post_b.x, weight, b_t, pre_a_t, post_b_t),
            math_funcs::cubic_interpolate_in_time(self.y, b.y, pre_a.y, post_b.y, weight, b_t, pre_a_t, post_b_t),
            math_funcs::cubic_interpolate_in_time(self.z, b.z, pre_a.z, post_b.z, weight, b_t, pre_a_t, post_b_t),
            math_funcs::cubic_interpolate_in_time(self.w, b.w, pre_a.w, post_b.w, weight, b_t, pre_a_t, post_b_t),
        )
    }

    #[inline]
    pub fn is_equal_approx(self, o: Self) -> bool {
        is_equal_approx_real(self.x, o.x) && is_equal_approx_real(self.y, o.y)
            && is_equal_approx_real(self.z, o.z) && is_equal_approx_real(self.w, o.w)
    }

    // Same semantics as Math::is_same: equal values, or both NaN.
    #[inline]
    pub fn is_same(self, o: Self) -> bool {
        is_same_real(self.x, o.x) && is_same_real(self.y, o.y)
            && is_same_real(self.z, o.z) && is_same_real(self.w, o.w)
    }

    #[inline]
    pub fn is_zero_approx(self) -> bool {
        self.x.abs() < CMP_EPSILON && self.y.abs() < CMP_EPSILON
            && self.z.abs() < CMP_EPSILON && self.w.abs() < CMP_EPSILON
    }

    #[inline]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite() && self.w.is_finite()
    }
}

#[inline] fn sign(v: Real) -> Real { if v < 0.0 { -1.0 } else if v > 0.0 { 1.0 } else { 0.0 } }
#[inline] fn clamp(v: Real, lo: Real, hi: Real) -> Real { if v < lo { lo } else if v > hi { hi } else { v } }
#[inline] fn snapped(v: Real, step: Real) -> Real { if step != 0.0 { ((v / step) + 0.5).floor() * step } else { v } }
#[inline] fn is_same_real(a: Real, b: Real) -> bool { a == b || (a.is_nan() && b.is_nan()) }
#[inline] fn fposmod(x: Real, y: Real) -> Real {
    let mut v = x % y;
    if (v < 0.0 && y > 0.0) || (v > 0.0 && y < 0.0) { v += y; }
    v + 0.0
}

impl std::ops::Sub for Vector4 {
    type Output = Self;
    #[inline]
    fn sub(self, r: Self) -> Self { Self::new(self.x - r.x, self.y - r.y, self.z - r.z, self.w - r.w) }
}

// C ABI: pointers for all Vector4 arguments/results, as in vector2.rs.
#[no_mangle] pub unsafe extern "C" fn godot_vector4_lerp(v: *const Vector4, to: *const Vector4, weight: Real, out: *mut Vector4) { *out = (*v).lerp(*to, weight); }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_cubic_interpolate(v: *const Vector4, b: *const Vector4, pre_a: *const Vector4, post_b: *const Vector4, weight: Real, out: *mut Vector4) {
    *out = (*v).cubic_interpolate(*b, *pre_a, *post_b, weight);
}
#[no_mangle] pub unsafe extern "C" fn godot_vector4_cubic_interpolate_in_time(
    v: *const Vector4, b: *const Vector4, pre_a: *const Vector4, post_b: *const Vector4,
    weight: Real, b_t: Real, pre_a_t: Real, post_b_t: Real, out: *mut Vector4,
) {
    *out = (*v).cubic_interpolate_in_time(*b, *pre_a, *post_b, weight, b_t, pre_a_t, post_b_t);
}
#[no_mangle] pub unsafe extern "C" fn godot_vector4_min_axis_index(v: *const Vector4) -> i32 { (*v).min_axis_index() }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_max_axis_index(v: *const Vector4) -> i32 { (*v).max_axis_index() }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_is_equal_approx(a: *const Vector4, b: *const Vector4) -> bool { (*a).is_equal_approx(*b) }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_is_same(a: *const Vector4, b: *const Vector4) -> bool { (*a).is_same(*b) }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_is_zero_approx(v: *const Vector4) -> bool { (*v).is_zero_approx() }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_is_finite(v: *const Vector4) -> bool { (*v).is_finite() }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_length(v: *const Vector4) -> Real { (*v).length() }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_normalize(v: *mut Vector4) { (*v).normalize(); }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_normalized(v: *const Vector4, out: *mut Vector4) { *out = (*v).normalized(); }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_is_normalized(v: *const Vector4) -> bool { (*v).is_normalized() }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_distance_to(a: *const Vector4, b: *const Vector4) -> Real { (*a).distance_to(*b) }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_distance_squared_to(a: *const Vector4, b: *const Vector4) -> Real { (*a).distance_squared_to(*b) }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_direction_to(a: *const Vector4, b: *const Vector4, out: *mut Vector4) { *out = (*a).direction_to(*b); }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_abs(v: *const Vector4, out: *mut Vector4) { *out = (*v).abs(); }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_sign(v: *const Vector4, out: *mut Vector4) { *out = (*v).sign(); }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_floor(v: *const Vector4, out: *mut Vector4) { *out = (*v).floor(); }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_ceil(v: *const Vector4, out: *mut Vector4) { *out = (*v).ceil(); }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_round(v: *const Vector4, out: *mut Vector4) { *out = (*v).round(); }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_posmod(v: *const Vector4, m: Real, out: *mut Vector4) { *out = (*v).posmod(m); }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_posmodv(v: *const Vector4, m: *const Vector4, out: *mut Vector4) { *out = (*v).posmodv(*m); }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_snapped(v: *const Vector4, step: *const Vector4, out: *mut Vector4) { *out = (*v).snapped(*step); }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_snappedf(v: *const Vector4, step: Real, out: *mut Vector4) { *out = (*v).snappedf(step); }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_inverse(v: *const Vector4, out: *mut Vector4) { *out = (*v).inverse(); }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_clamp(v: *const Vector4, min: *const Vector4, max: *const Vector4, out: *mut Vector4) { *out = (*v).clamp(*min, *max); }
#[no_mangle] pub unsafe extern "C" fn godot_vector4_clampf(v: *const Vector4, min: Real, max: Real, out: *mut Vector4) { *out = (*v).clampf(min, max); }
