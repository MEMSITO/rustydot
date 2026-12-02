//**************************************************************************
//  vector2.rs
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

use crate::math_defs::{is_equal_approx_real, Real, CMP_EPSILON};

use crate::math_defs::UNIT_EPSILON;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vector2 {
    pub x: Real,
    pub y: Real,
}

impl Vector2 {
    #[inline]
    pub const fn new(x: Real, y: Real) -> Self { Self { x, y } }

    #[inline]
    pub fn angle(self) -> Real { self.y.atan2(self.x) }

    #[inline]
    pub fn from_angle(angle: Real) -> Self { Self::new(angle.cos(), angle.sin()) }

    #[inline]
    pub fn length_squared(self) -> Real { self.x * self.x + self.y * self.y }

    #[inline]
    pub fn length(self) -> Real { self.length_squared().sqrt() }

    #[inline]
    pub fn normalize(&mut self) {
        if !self.is_finite() { *self = Self::default(); return; }
        let l2 = self.length_squared();
        if l2 == 0.0 { *self = Self::default(); } else {
            let l = l2.sqrt();
            self.x /= l;
            self.y /= l;
        }
    }

    #[inline]
    pub fn normalized(self) -> Self { let mut v = self; v.normalize(); v }

    #[inline]
    pub fn is_normalized(self) -> bool { self.is_normalized_with_tolerance(UNIT_EPSILON) }

    #[inline]
    pub fn distance_squared_to(self, other: Self) -> Real {
        let dx = self.x - other.x; let dy = self.y - other.y; dx * dx + dy * dy
    }

    #[inline]
    pub fn distance_to(self, other: Self) -> Real { self.distance_squared_to(other).sqrt() }

    #[inline]
    pub fn dot(self, other: Self) -> Real { self.x * other.x + self.y * other.y }

    #[inline]
    pub fn cross(self, other: Self) -> Real { self.x * other.y - self.y * other.x }

    #[inline]
    pub fn angle_to(self, other: Self) -> Real { self.cross(other).atan2(self.dot(other)) }

    #[inline]
    pub fn angle_to_point(self, other: Self) -> Real { (other - self).angle() }

    #[inline]
    pub fn sign(self) -> Self { Self::new(sign(self.x), sign(self.y)) }

    #[inline]
    pub fn floor(self) -> Self { Self::new(self.x.floor(), self.y.floor()) }

    #[inline]
    pub fn ceil(self) -> Self { Self::new(self.x.ceil(), self.y.ceil()) }

    #[inline]
    pub fn round(self) -> Self { Self::new(self.x.round(), self.y.round()) }

    #[inline]
    pub fn rotated(self, angle: Real) -> Self {
        let (s, c) = angle.sin_cos();
        Self::new(self.x * c - self.y * s, self.x * s + self.y * c)
    }

    #[inline]
    pub fn posmod(self, modulo: Real) -> Self {
        Self::new(fposmod(self.x, modulo), fposmod(self.y, modulo))
    }

    #[inline]
    pub fn posmodv(self, modulo: Self) -> Self {
        Self::new(fposmod(self.x, modulo.x), fposmod(self.y, modulo.y))
    }

    #[inline]
    pub fn project(self, to: Self) -> Self { to * (self.dot(to) / to.length_squared()) }

    #[inline]
    pub fn clamp(self, min: Self, max: Self) -> Self {
        Self::new(clamp(self.x, min.x, max.x), clamp(self.y, min.y, max.y))
    }

    #[inline]
    pub fn clampf(self, min: Real, max: Real) -> Self {
        Self::new(clamp(self.x, min, max), clamp(self.y, min, max))
    }

    #[inline]
    pub fn snapped(self, step: Self) -> Self {
        Self::new(snapped(self.x, step.x), snapped(self.y, step.y))
    }

    #[inline]
    pub fn snappedf(self, step: Real) -> Self { Self::new(snapped(self.x, step), snapped(self.y, step)) }

    #[inline]
    pub fn limit_length(self, max_len: Real) -> Self {
        let l = self.length();
        if l > 0.0 && max_len < l { self / l * max_len } else { self }
    }

    #[inline]
    pub fn move_toward(self, to: Self, delta: Real) -> Self {
        let diff = to - self;
        let len = diff.length();
        if len <= delta || len < CMP_EPSILON { to } else { self + diff / len * delta }
    }

    #[inline]
    pub fn slide(self, normal: Self) -> Self { self - normal * self.dot(normal) }

    #[inline]
    pub fn reflect(self, normal: Self) -> Self { normal * (2.0 * self.dot(normal)) - self }

    #[inline]
    pub fn bounce(self, normal: Self) -> Self { -self.reflect(normal) }

    #[inline]
    pub fn is_equal_approx(self, other: Self) -> bool {
        is_equal_approx_real(self.x, other.x) && is_equal_approx_real(self.y, other.y)
    }

    #[inline]
    pub fn is_same(self, other: Self) -> bool {
        self.x.to_bits() == other.x.to_bits() && self.y.to_bits() == other.y.to_bits()
    }

    #[inline]
    pub fn is_zero_approx(self) -> bool { self.x.abs() < CMP_EPSILON && self.y.abs() < CMP_EPSILON }

    #[inline]
    pub fn is_finite(self) -> bool { self.x.is_finite() && self.y.is_finite() }
}

#[inline] fn sign(v: Real) -> Real { if v < 0.0 { -1.0 } else if v > 0.0 { 1.0 } else { 0.0 } }
#[inline] fn clamp(v: Real, lo: Real, hi: Real) -> Real { if v < lo { lo } else if v > hi { hi } else { v } }
#[inline] fn snapped(v: Real, step: Real) -> Real { if step == 0.0 { v } else { ((v / step) + 0.5).floor() * step } }
#[inline] fn fposmod(x: Real, y: Real) -> Real {
    let mut v = x % y;
    if (v < 0.0 && y > 0.0) || (v > 0.0 && y < 0.0) { v += y; }
    v + 0.0
}


impl std::ops::Add for Vector2 { type Output = Self; fn add(self, r: Self) -> Self { Self::new(self.x + r.x, self.y + r.y) } }
impl std::ops::Sub for Vector2 { type Output = Self; fn sub(self, r: Self) -> Self { Self::new(self.x - r.x, self.y - r.y) } }
impl std::ops::Mul<Real> for Vector2 { type Output = Self; fn mul(self, r: Real) -> Self { Self::new(self.x * r, self.y * r) } }
impl std::ops::Div<Real> for Vector2 { type Output = Self; fn div(self, r: Real) -> Self { Self::new(self.x / r, self.y / r) } }
impl std::ops::Neg for Vector2 { type Output = Self; fn neg(self) -> Self { Self::new(-self.x, -self.y) } }

// C ABI: use pointers for Vector2 arguments/results to avoid platform-specific
// aggregate passing conventions at the C++/Rust boundary.


impl Vector2 {
    #[inline]
    pub fn lerp(self, to: Self, weight: Real) -> Self {
        Self::new(crate::math_funcs::lerp(self.x, to.x, weight), crate::math_funcs::lerp(self.y, to.y, weight))
    }

    #[inline]
    pub fn cubic_interpolate(self, b: Self, pre_a: Self, post_b: Self, weight: Real) -> Self {
        Self::new(crate::math_funcs::cubic_interpolate(self.x, b.x, pre_a.x, post_b.x, weight), crate::math_funcs::cubic_interpolate(self.y, b.y, pre_a.y, post_b.y, weight))
    }

    #[inline]
    pub fn cubic_interpolate_in_time(self, b: Self, pre_a: Self, post_b: Self, weight: Real, b_t: Real, pre_a_t: Real, post_b_t: Real) -> Self {
        Self::new(crate::math_funcs::cubic_interpolate_in_time(self.x, b.x, pre_a.x, post_b.x, weight, b_t, pre_a_t, post_b_t), crate::math_funcs::cubic_interpolate_in_time(self.y, b.y, pre_a.y, post_b.y, weight, b_t, pre_a_t, post_b_t))
    }

    #[inline]
    pub fn bezier_interpolate(self, control_1: Self, control_2: Self, end: Self, t: Real) -> Self {
        Self::new(crate::math_funcs::bezier_interpolate(self.x, control_1.x, control_2.x, end.x, t), crate::math_funcs::bezier_interpolate(self.y, control_1.y, control_2.y, end.y, t))
    }

    #[inline]
    pub fn bezier_derivative(self, control_1: Self, control_2: Self, end: Self, t: Real) -> Self {
        Self::new(crate::math_funcs::bezier_derivative(self.x, control_1.x, control_2.x, end.x, t), crate::math_funcs::bezier_derivative(self.y, control_1.y, control_2.y, end.y, t))
    }

    pub fn slerp(self, to: Self, weight: Real) -> Self {
        let start_sq = self.length_squared();
        let end_sq = to.length_squared();
        if start_sq == 0.0 || end_sq == 0.0 { return self.lerp(to, weight); }
        let start = start_sq.sqrt();
        let length = crate::math_funcs::lerp(start, end_sq.sqrt(), weight);
        self.rotated(self.angle_to(to) * weight) * (length / start)
    }
}


#[cfg(test)]
mod interpolation_tests {
    use super::*;
    #[test]
    fn interpolation_endpoints() {
        let a = Vector2::new(1.0, 0.0);
        let b = Vector2::new(0.0, 2.0);
        assert!(a.slerp(b, 0.0).is_equal_approx(a));
        assert!(a.slerp(b, 1.0).is_equal_approx(b));
        assert!(a.bezier_interpolate(a, b, b, 0.0).is_equal_approx(a));
        assert!(a.bezier_interpolate(a, b, b, 1.0).is_equal_approx(b));
        assert!(Vector2::default().slerp(b, 0.5).is_equal_approx(b * 0.5));
    }
}

impl Vector2 {
    pub fn is_normalized_with_tolerance(self, tolerance: Real) -> bool {
        let l2 = self.length_squared();
        l2 == 1.0 || (l2 - 1.0).abs() < tolerance
    }
}


#[path = "../ffi/vector2.rs"]
pub mod ffi;
pub use self::ffi::*;
