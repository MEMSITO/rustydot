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

use crate::aabb::{is_equal_approx_real, Real, CMP_EPSILON};

const UNIT_EPSILON: Real = 0.00001;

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
    pub fn is_normalized(self) -> bool {
        let l2 = self.length_squared();
        if l2 == 1.0 { return true; }
        let mut tolerance = UNIT_EPSILON * l2.abs();
        if tolerance < UNIT_EPSILON { tolerance = UNIT_EPSILON; }
        (l2 - 1.0).abs() < tolerance
    }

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
#[no_mangle] pub unsafe extern "C" fn godot_vector2_angle(v: *const Vector2) -> Real { (*v).angle() }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_from_angle(a: Real, out: *mut Vector2) { *out = Vector2::from_angle(a); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_length(v: *const Vector2) -> Real { (*v).length() }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_length_squared(v: *const Vector2) -> Real { (*v).length_squared() }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_normalize(v: *mut Vector2) { (*v).normalize(); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_normalized(v: *const Vector2, out: *mut Vector2) { *out = (*v).normalized(); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_is_normalized(v: *const Vector2) -> bool { (*v).is_normalized() }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_distance_to(a: *const Vector2, b: *const Vector2) -> Real { (*a).distance_to(*b) }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_distance_squared_to(a: *const Vector2, b: *const Vector2) -> Real { (*a).distance_squared_to(*b) }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_angle_to(a: *const Vector2, b: *const Vector2) -> Real { (*a).angle_to(*b) }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_angle_to_point(a: *const Vector2, b: *const Vector2) -> Real { (*a).angle_to_point(*b) }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_dot(a: *const Vector2, b: *const Vector2) -> Real { (*a).dot(*b) }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_cross(a: *const Vector2, b: *const Vector2) -> Real { (*a).cross(*b) }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_sign(v: *const Vector2, out: *mut Vector2) { *out = (*v).sign(); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_floor(v: *const Vector2, out: *mut Vector2) { *out = (*v).floor(); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_ceil(v: *const Vector2, out: *mut Vector2) { *out = (*v).ceil(); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_round(v: *const Vector2, out: *mut Vector2) { *out = (*v).round(); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_rotated(v: *const Vector2, a: Real, out: *mut Vector2) { *out = (*v).rotated(a); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_posmod(v: *const Vector2, m: Real, out: *mut Vector2) { *out = (*v).posmod(m); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_posmodv(v: *const Vector2, m: *const Vector2, out: *mut Vector2) { *out = (*v).posmodv(*m); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_project(v: *const Vector2, to: *const Vector2, out: *mut Vector2) { *out = (*v).project(*to); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_clamp(v: *const Vector2, min: *const Vector2, max: *const Vector2, out: *mut Vector2) { *out = (*v).clamp(*min, *max); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_clampf(v: *const Vector2, min: Real, max: Real, out: *mut Vector2) { *out = (*v).clampf(min, max); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_snapped(v: *const Vector2, step: *const Vector2, out: *mut Vector2) { *out = (*v).snapped(*step); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_snappedf(v: *const Vector2, step: Real, out: *mut Vector2) { *out = (*v).snappedf(step); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_limit_length(v: *const Vector2, len: Real, out: *mut Vector2) { *out = (*v).limit_length(len); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_move_toward(v: *const Vector2, to: *const Vector2, delta: Real, out: *mut Vector2) { *out = (*v).move_toward(*to, delta); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_slide(v: *const Vector2, n: *const Vector2, out: *mut Vector2) { *out = (*v).slide(*n); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_bounce(v: *const Vector2, n: *const Vector2, out: *mut Vector2) { *out = (*v).bounce(*n); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_reflect(v: *const Vector2, n: *const Vector2, out: *mut Vector2) { *out = (*v).reflect(*n); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_is_equal_approx(a: *const Vector2, b: *const Vector2) -> bool { (*a).is_equal_approx(*b) }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_is_same(a: *const Vector2, b: *const Vector2) -> bool { (*a).is_same(*b) }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_is_zero_approx(v: *const Vector2) -> bool { (*v).is_zero_approx() }
#[no_mangle] pub unsafe extern "C" fn godot_vector2_is_finite(v: *const Vector2) -> bool { (*v).is_finite() }
