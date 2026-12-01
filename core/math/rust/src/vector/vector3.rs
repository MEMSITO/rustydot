//**************************************************************************
//  vector3.rs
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
use crate::vector2::Vector2;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vector3 {
    pub x: Real,
    pub y: Real,
    pub z: Real,
}

const _: () = assert!(std::mem::size_of::<Vector3>() == 3 * std::mem::size_of::<Real>());

impl Vector3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };

    #[inline]
    pub const fn new(x: Real, y: Real, z: Real) -> Self { Self { x, y, z } }

    #[inline]
    pub fn zero(&mut self) { self.x = 0.0; self.y = 0.0; self.z = 0.0; }

    #[inline]
    pub fn dot(self, other: Self) -> Real { self.x * other.x + self.y * other.y + self.z * other.z }

    #[inline]
    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    #[inline]
    pub fn length_squared(self) -> Real { self.dot(self) }

    #[inline]
    pub fn length(self) -> Real { self.length_squared().sqrt() }

    // Matches the C++ implementation: non-finite or zero-length vectors become (0, 0, 0).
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
        }
    }

    #[inline]
    pub fn normalized(self) -> Self { let mut v = self; v.normalize(); v }

    #[inline]
    pub fn abs(self) -> Self { Self::new(self.x.abs(), self.y.abs(), self.z.abs()) }

    #[inline]
    pub fn minf(self, scalar: Real) -> Self {
        Self::new(self.x.min(scalar), self.y.min(scalar), self.z.min(scalar))
    }

    #[inline]
    pub fn snapped(self, step: Self) -> Self {
        Self::new(snapped(self.x, step.x), snapped(self.y, step.y), snapped(self.z, step.z))
    }

    #[inline]
    pub fn snappedf(self, step: Real) -> Self {
        Self::new(snapped(self.x, step), snapped(self.y, step), snapped(self.z, step))
    }

    #[inline]
    pub fn limit_length(self, max_len: Real) -> Self {
        let l = self.length();
        if l > 0.0 && max_len < l { (self / l) * max_len } else { self }
    }

    #[inline]
    pub fn move_toward(self, to: Self, delta: Real) -> Self {
        let vd = to - self;
        let len = vd.length();
        if len <= delta || len < CMP_EPSILON { to } else { self + vd / len * delta }
    }

    pub fn octahedron_encode(self) -> Vector2 {
        let n = self / (self.x.abs() + self.y.abs() + self.z.abs());
        let (ox, oy) = if n.z >= 0.0 {
            (n.x, n.y)
        } else {
            (
                (1.0 - n.y.abs()) * if n.x >= 0.0 { 1.0 } else { -1.0 },
                (1.0 - n.x.abs()) * if n.y >= 0.0 { 1.0 } else { -1.0 },
            )
        };
        Vector2::new(ox * 0.5 + 0.5, oy * 0.5 + 0.5)
    }

    pub fn octahedron_decode(oct: Vector2) -> Self {
        let f = Vector2::new(oct.x * 2.0 - 1.0, oct.y * 2.0 - 1.0);
        let mut n = Self::new(f.x, f.y, 1.0 - f.x.abs() - f.y.abs());
        let t = clamp(-n.z, 0.0, 1.0);
        n.x += if n.x >= 0.0 { -t } else { t };
        n.y += if n.y >= 0.0 { -t } else { t };
        n.normalized()
    }

    pub fn octahedron_tangent_encode(self, sign: f32) -> Vector2 {
        let bias: Real = 1.0 / 32767.0;
        let mut res = self.octahedron_encode();
        // Same semantics as the MAX macro (not f32::max).
        res.y = if res.y > bias { res.y } else { bias };
        res.y = res.y * 0.5 + 0.5;
        res.y = if sign >= 0.0 { res.y } else { 1.0 - res.y };
        res
    }

    pub fn octahedron_tangent_decode(oct: Vector2) -> (Self, f32) {
        let mut compressed = oct;
        compressed.y = compressed.y * 2.0 - 1.0;
        let sign = if compressed.y >= 0.0 { 1.0 } else { -1.0 };
        compressed.y = compressed.y.abs();
        (Self::octahedron_decode(compressed), sign)
    }

    #[inline]
    pub fn is_equal_approx(self, other: Self) -> bool {
        is_equal_approx_real(self.x, other.x)
            && is_equal_approx_real(self.y, other.y)
            && is_equal_approx_real(self.z, other.z)
    }

    // Same semantics as Math::is_same: equal values, or both NaN.
    #[inline]
    pub fn is_same(self, other: Self) -> bool {
        is_same_real(self.x, other.x) && is_same_real(self.y, other.y) && is_same_real(self.z, other.z)
    }

    #[inline]
    pub fn is_zero_approx(self) -> bool {
        self.x.abs() < CMP_EPSILON && self.y.abs() < CMP_EPSILON && self.z.abs() < CMP_EPSILON
    }

    #[inline]
    pub fn is_finite(self) -> bool { self.x.is_finite() && self.y.is_finite() && self.z.is_finite() }

    #[inline]
    pub fn get(self, axis: usize) -> Real {
        match axis {
            0 => self.x,
            1 => self.y,
            2 => self.z,
            _ => panic!("Invalid axis index"),
        }
    }

    #[inline]
    pub fn set(&mut self, axis: usize, val: Real) {
        match axis {
            0 => self.x = val,
            1 => self.y = val,
            2 => self.z = val,
            _ => panic!("Invalid axis index"),
        }
    }
}

#[inline] fn clamp(v: Real, lo: Real, hi: Real) -> Real { if v < lo { lo } else if v > hi { hi } else { v } }
#[inline] fn snapped(v: Real, step: Real) -> Real { if step != 0.0 { ((v / step) + 0.5).floor() * step } else { v } }
#[inline] fn is_same_real(a: Real, b: Real) -> bool { a == b || (a.is_nan() && b.is_nan()) }

impl std::ops::Add for Vector3 { type Output = Self; #[inline] fn add(self, r: Self) -> Self { Self::new(self.x + r.x, self.y + r.y, self.z + r.z) } }
impl std::ops::AddAssign for Vector3 { #[inline] fn add_assign(&mut self, r: Self) { self.x += r.x; self.y += r.y; self.z += r.z; } }
impl std::ops::Sub for Vector3 { type Output = Self; #[inline] fn sub(self, r: Self) -> Self { Self::new(self.x - r.x, self.y - r.y, self.z - r.z) } }
impl std::ops::SubAssign for Vector3 { #[inline] fn sub_assign(&mut self, r: Self) { self.x -= r.x; self.y -= r.y; self.z -= r.z; } }
impl std::ops::Mul<Real> for Vector3 { type Output = Self; #[inline] fn mul(self, r: Real) -> Self { Self::new(self.x * r, self.y * r, self.z * r) } }
impl std::ops::Div<Real> for Vector3 { type Output = Self; #[inline] fn div(self, r: Real) -> Self { Self::new(self.x / r, self.y / r, self.z / r) } }
impl std::ops::DivAssign<Real> for Vector3 { #[inline] fn div_assign(&mut self, r: Real) { self.x /= r; self.y /= r; self.z /= r; } }
impl std::ops::Neg for Vector3 { type Output = Self; #[inline] fn neg(self) -> Self { Self::new(-self.x, -self.y, -self.z) } }

// C ABI: pointers for all Vector2/Vector3 arguments/results, as in vector2.rs.
// rotate/rotated/outer stay in C++ because they depend on Basis.


impl Vector3 {
    #[inline]
    pub fn lerp(self, to: Self, weight: Real) -> Self {
        Self::new(crate::math_funcs::lerp(self.x, to.x, weight), crate::math_funcs::lerp(self.y, to.y, weight), crate::math_funcs::lerp(self.z, to.z, weight))
    }

    #[inline]
    pub fn cubic_interpolate(self, b: Self, pre_a: Self, post_b: Self, weight: Real) -> Self {
        Self::new(crate::math_funcs::cubic_interpolate(self.x, b.x, pre_a.x, post_b.x, weight), crate::math_funcs::cubic_interpolate(self.y, b.y, pre_a.y, post_b.y, weight), crate::math_funcs::cubic_interpolate(self.z, b.z, pre_a.z, post_b.z, weight))
    }

    #[inline]
    pub fn cubic_interpolate_in_time(self, b: Self, pre_a: Self, post_b: Self, weight: Real, b_t: Real, pre_a_t: Real, post_b_t: Real) -> Self {
        Self::new(crate::math_funcs::cubic_interpolate_in_time(self.x, b.x, pre_a.x, post_b.x, weight, b_t, pre_a_t, post_b_t), crate::math_funcs::cubic_interpolate_in_time(self.y, b.y, pre_a.y, post_b.y, weight, b_t, pre_a_t, post_b_t), crate::math_funcs::cubic_interpolate_in_time(self.z, b.z, pre_a.z, post_b.z, weight, b_t, pre_a_t, post_b_t))
    }

    #[inline]
    pub fn bezier_interpolate(self, control_1: Self, control_2: Self, end: Self, t: Real) -> Self {
        Self::new(crate::math_funcs::bezier_interpolate(self.x, control_1.x, control_2.x, end.x, t), crate::math_funcs::bezier_interpolate(self.y, control_1.y, control_2.y, end.y, t), crate::math_funcs::bezier_interpolate(self.z, control_1.z, control_2.z, end.z, t))
    }

    #[inline]
    pub fn bezier_derivative(self, control_1: Self, control_2: Self, end: Self, t: Real) -> Self {
        Self::new(crate::math_funcs::bezier_derivative(self.x, control_1.x, control_2.x, end.x, t), crate::math_funcs::bezier_derivative(self.y, control_1.y, control_2.y, end.y, t), crate::math_funcs::bezier_derivative(self.z, control_1.z, control_2.z, end.z, t))
    }

    pub fn angle_to(self, to: Self) -> Real { self.cross(to).length().atan2(self.dot(to)) }

    pub fn signed_angle_to(self, to: Self, axis: Self) -> Real {
        let cross = self.cross(to);
        let angle = cross.length().atan2(self.dot(to));
        if cross.dot(axis) < 0.0 { -angle } else { angle }
    }

    pub fn project(self, to: Self) -> Self { to * (self.dot(to) / to.length_squared()) }

    pub fn rotated(self, axis: Self, angle: Real) -> Self {
        crate::basis::Basis::from_axis_angle(axis, angle).xform(self)
    }

    pub fn slerp(self, to: Self, weight: Real) -> Self {
        let start_sq = self.length_squared();
        let end_sq = to.length_squared();
        if start_sq == 0.0 || end_sq == 0.0 { return self.lerp(to, weight); }
        let axis = self.cross(to);
        let axis_sq = axis.length_squared();
        if axis_sq == 0.0 { return self.lerp(to, weight); }
        let axis = axis / axis_sq.sqrt();
        let start = start_sq.sqrt();
        let length = crate::math_funcs::lerp(start, end_sq.sqrt(), weight);
        self.rotated(axis, self.angle_to(to) * weight) * (length / start)
    }
}


#[cfg(test)]
mod interpolation_tests {
    use super::*;
    #[test]
    fn interpolation_endpoints() {
        let a = Vector3::new(1.0, 0.0, 0.0);
        let b = Vector3::new(0.0, 2.0, 0.0);
        assert!(a.slerp(b, 0.0).is_equal_approx(a));
        assert!(a.slerp(b, 1.0).is_equal_approx(b));
        assert!(a.bezier_interpolate(a, b, b, 0.0).is_equal_approx(a));
        assert!(a.bezier_interpolate(a, b, b, 1.0).is_equal_approx(b));
        assert!(Vector3::default().slerp(b, 0.5).is_equal_approx(b * 0.5));
    }
}

#[path = "../ffi/vector3.rs"]
pub mod ffi;
pub use self::ffi::*;
