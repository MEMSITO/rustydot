//**************************************************************************
//  plane.rs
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

use crate::aabb::{is_equal_approx_real, Real, Vector3, CMP_EPSILON};

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Plane {
    pub normal: Vector3,
    pub d: Real,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClockDirection {
    Clockwise = 0,
    CounterClockwise = 1,
}

impl Vector3 {
    #[inline]
    pub fn zero(&mut self) {
        self.x = 0.0;
        self.y = 0.0;
        self.z = 0.0;
    }

    #[inline]
    pub fn length_squared(self) -> Real {
        self.dot(self)
    }

    #[inline]
    pub fn length(self) -> Real {
        self.length_squared().sqrt()
    }

    #[inline]
    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    #[inline]
    pub fn normalize(&mut self) {
        let len_sq = self.length_squared();
        if len_sq == 0.0 {
            self.zero();
        } else {
            *self /= len_sq.sqrt();
        }
    }
}

impl std::ops::Neg for Vector3 {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }
}

impl std::ops::Div<Real> for Vector3 {
    type Output = Self;
    #[inline]
    fn div(self, rhs: Real) -> Self {
        Self::new(self.x / rhs, self.y / rhs, self.z / rhs)
    }
}

impl std::ops::DivAssign<Real> for Vector3 {
    #[inline]
    fn div_assign(&mut self, rhs: Real) {
        self.x /= rhs;
        self.y /= rhs;
        self.z /= rhs;
    }
}

#[inline]
fn is_zero_approx_real(a: Real) -> bool {
    a.abs() < CMP_EPSILON
}

impl Plane {
    pub const PLANE_YZ: Self = Self {
        normal: Vector3::new(1.0, 0.0, 0.0),
        d: 0.0,
    };
    pub const PLANE_XZ: Self = Self {
        normal: Vector3::new(0.0, 1.0, 0.0),
        d: 0.0,
    };
    pub const PLANE_XY: Self = Self {
        normal: Vector3::new(0.0, 0.0, 1.0),
        d: 0.0,
    };

    #[inline]
    pub const fn new(a: Real, b: Real, c: Real, d: Real) -> Self {
        Self {
            normal: Vector3::new(a, b, c),
            d,
        }
    }

    #[inline]
    pub const fn from_normal_d(normal: Vector3, d: Real) -> Self {
        Self { normal, d }
    }

    #[inline]
    pub fn from_normal_point(normal: Vector3, point: Vector3) -> Self {
        Self {
            normal,
            d: normal.dot(point),
        }
    }

    pub fn from_points(
        p1: Vector3,
        p2: Vector3,
        p3: Vector3,
        dir: ClockDirection,
    ) -> Self {
        let mut normal = if dir == ClockDirection::Clockwise {
            (p1 - p3).cross(p1 - p2)
        } else {
            (p1 - p2).cross(p1 - p3)
        };
        normal.normalize();
        let d = normal.dot(p1);
        Self { normal, d }
    }

    #[inline]
    pub fn set_normal(&mut self, normal: Vector3) {
        self.normal = normal;
    }

    #[inline]
    pub fn get_normal(&self) -> Vector3 {
        self.normal
    }

    #[inline]
    pub fn zero(&mut self) {
        self.normal.zero();
        self.d = 0.0;
    }

    pub fn normalize(&mut self) {
        let l = self.normal.length();
        if l == 0.0 {
            self.zero();
            return;
        }
        self.normal /= l;
        self.d /= l;
    }

    #[inline]
    pub fn normalized(&self) -> Self {
        let mut p = *self;
        p.normalize();
        p
    }

    #[inline]
    pub fn get_center(&self) -> Vector3 {
        self.normal * self.d
    }

    pub fn get_any_perpendicular_normal(&self) -> Vector3 {
        const P1: Vector3 = Vector3::new(1.0, 0.0, 0.0);
        const P2: Vector3 = Vector3::new(0.0, 1.0, 0.0);

        let mut p = if self.normal.dot(P1).abs() > 0.99 {
            P2
        } else {
            P1
        };

        p -= self.normal * self.normal.dot(p);
        p.normalize();
        p
    }

    #[inline]
    pub fn is_point_over(&self, point: Vector3) -> bool {
        self.normal.dot(point) > self.d
    }

    #[inline]
    pub fn distance_to(&self, point: Vector3) -> Real {
        self.normal.dot(point) - self.d
    }

    #[inline]
    pub fn has_point(&self, point: Vector3, tolerance: Real) -> bool {
        let dist = (self.normal.dot(point) - self.d).abs();
        dist <= tolerance
    }

    pub fn intersect_3(
        &self,
        plane1: &Self,
        plane2: &Self,
        result: Option<&mut Vector3>,
    ) -> bool {
        let normal0 = self.normal;
        let normal1 = plane1.normal;
        let normal2 = plane2.normal;

        let denom = normal0.cross(normal1).dot(normal2);
        if is_zero_approx_real(denom) {
            return false;
        }

        if let Some(res) = result {
            *res = ((normal1.cross(normal2) * self.d)
                + (normal2.cross(normal0) * plane1.d)
                + (normal0.cross(normal1) * plane2.d))
                / denom;
        }

        true
    }

    pub fn intersects_ray(
        &self,
        from: Vector3,
        dir: Vector3,
        intersection: Option<&mut Vector3>,
    ) -> bool {
        let den = self.normal.dot(dir);
        if is_zero_approx_real(den) {
            return false;
        }

        let mut dist = (self.normal.dot(from) - self.d) / den;
        if dist > CMP_EPSILON {
            return false;
        }

        dist = -dist;
        if let Some(inter) = intersection {
            *inter = from + dir * dist;
        }

        true
    }

    pub fn intersects_segment(
        &self,
        begin: Vector3,
        end: Vector3,
        intersection: Option<&mut Vector3>,
    ) -> bool {
        let segment = begin - end;
        let den = self.normal.dot(segment);
        if is_zero_approx_real(den) {
            return false;
        }

        let mut dist = (self.normal.dot(begin) - self.d) / den;
        if dist < -CMP_EPSILON || dist > (1.0 + CMP_EPSILON) {
            return false;
        }

        dist = -dist;
        if let Some(inter) = intersection {
            *inter = begin + segment * dist;
        }

        true
    }

    #[inline]
    pub fn project(&self, point: Vector3) -> Vector3 {
        point - self.normal * self.distance_to(point)
    }

    #[inline]
    pub fn neg(&self) -> Self {
        Self::from_normal_d(-self.normal, -self.d)
    }

    #[inline]
    pub fn is_equal_approx(&self, other: &Self) -> bool {
        self.normal.is_equal_approx(other.normal) && is_equal_approx_real(self.d, other.d)
    }

    #[inline]
    pub fn is_same(&self, other: &Self) -> bool {
        self.normal.is_same(other.normal) && self.d.to_bits() == other.d.to_bits()
    }

    #[inline]
    pub fn is_equal_approx_any_side(&self, other: &Self) -> bool {
        (self.normal.is_equal_approx(other.normal) && is_equal_approx_real(self.d, other.d))
            || (self.normal.is_equal_approx(-other.normal) && is_equal_approx_real(self.d, -other.d))
    }

    #[inline]
    pub fn is_finite(&self) -> bool {
        self.normal.is_finite() && self.d.is_finite()
    }
}

// ============================================================================
// C FFI Bridge для Plane
// ============================================================================

#[no_mangle]
pub unsafe extern "C" fn godot_plane_from_points(
    p1: Vector3,
    p2: Vector3,
    p3: Vector3,
    dir: ClockDirection,
) -> Plane {
    Plane::from_points(p1, p2, p3, dir)
}

#[no_mangle]
pub unsafe extern "C" fn godot_plane_normalize(plane: *mut Plane) {
    (*plane).normalize();
}

#[no_mangle]
pub unsafe extern "C" fn godot_plane_normalized(plane: *const Plane) -> Plane {
    (*plane).normalized()
}

#[no_mangle]
pub unsafe extern "C" fn godot_plane_get_any_perpendicular_normal(plane: *const Plane) -> Vector3 {
    (*plane).get_any_perpendicular_normal()
}

#[no_mangle]
pub unsafe extern "C" fn godot_plane_intersect_3(
    plane: *const Plane,
    plane1: *const Plane,
    plane2: *const Plane,
    r_result: *mut Vector3,
) -> bool {
    (*plane).intersect_3(&*plane1, &*plane2, r_result.as_mut())
}

#[no_mangle]
pub unsafe extern "C" fn godot_plane_intersects_ray(
    plane: *const Plane,
    from: Vector3,
    dir: Vector3,
    p_intersection: *mut Vector3,
) -> bool {
    (*plane).intersects_ray(from, dir, p_intersection.as_mut())
}

#[no_mangle]
pub unsafe extern "C" fn godot_plane_intersects_segment(
    plane: *const Plane,
    begin: Vector3,
    end: Vector3,
    p_intersection: *mut Vector3,
) -> bool {
    (*plane).intersects_segment(begin, end, p_intersection.as_mut())
}

#[no_mangle]
pub unsafe extern "C" fn godot_plane_is_equal_approx(a: *const Plane, b: *const Plane) -> bool {
    (*a).is_equal_approx(&*b)
}

#[no_mangle]
pub unsafe extern "C" fn godot_plane_is_same(a: *const Plane, b: *const Plane) -> bool {
    (*a).is_same(&*b)
}

#[no_mangle]
pub unsafe extern "C" fn godot_plane_is_equal_approx_any_side(
    a: *const Plane,
    b: *const Plane,
) -> bool {
    (*a).is_equal_approx_any_side(&*b)
}

#[no_mangle]
pub unsafe extern "C" fn godot_plane_is_finite(plane: *const Plane) -> bool {
    (*plane).is_finite()
}
