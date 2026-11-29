//**************************************************************************
//  aabb.rs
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

#![allow(clippy::too_many_arguments)]
pub use crate::plane::Plane;

#[cfg(not(feature = "double_precision"))]
pub type Real = f32;
#[cfg(feature = "double_precision")]
pub type Real = f64;

pub(crate) const CMP_EPSILON: Real = 0.00001;

#[inline]
pub(crate) fn is_equal_approx_real(a: Real, b: Real) -> bool {
    if a == b {
        return true;
    }
    let mut tolerance = CMP_EPSILON * a.abs();
    if tolerance < CMP_EPSILON {
        tolerance = CMP_EPSILON;
    }
    (a - b).abs() < tolerance
}

#[inline]
fn fposmodp(x: Real, y: Real) -> Real {
    let mut value = x % y;
    if (value < 0.0 && y > 0.0) || (value > 0.0 && y < 0.0) {
        value += y;
    }
    value += 0.0;
    value
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vector3 {
    pub x: Real,
    pub y: Real,
    pub z: Real,
}

impl Vector3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };

    #[inline]
    pub const fn new(x: Real, y: Real, z: Real) -> Self {
        Self { x, y, z }
    }

    #[inline]
    pub fn dot(self, other: Self) -> Real {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    #[inline]
    pub fn abs(self) -> Self {
        Self {
            x: self.x.abs(),
            y: self.y.abs(),
            z: self.z.abs(),
        }
    }

    #[inline]
    pub fn minf(self, scalar: Real) -> Self {
        Self {
            x: self.x.min(scalar),
            y: self.y.min(scalar),
            z: self.z.min(scalar),
        }
    }

    #[inline]
    pub fn is_equal_approx(self, other: Self) -> bool {
        is_equal_approx_real(self.x, other.x)
            && is_equal_approx_real(self.y, other.y)
            && is_equal_approx_real(self.z, other.z)
    }

    #[inline]
    pub fn is_same(self, other: Self) -> bool {
        self.x.to_bits() == other.x.to_bits()
            && self.y.to_bits() == other.y.to_bits()
            && self.z.to_bits() == other.z.to_bits()
    }

    #[inline]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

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

impl std::ops::Add for Vector3 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl std::ops::AddAssign for Vector3 {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}

impl std::ops::Sub for Vector3 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl std::ops::SubAssign for Vector3 {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
        self.z -= rhs.z;
    }
}

impl std::ops::Mul<Real> for Vector3 {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Real) -> Self {
        Self::new(self.x * rhs, self.y * rhs, self.z * rhs)
    }
}


#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Aabb {
    pub position: Vector3,
    pub size: Vector3,
}

impl Aabb {
    #[inline]
    pub const fn new(position: Vector3, size: Vector3) -> Self {
        Self { position, size }
    }

    #[inline]
    pub fn get_volume(&self) -> Real {
        self.size.x * self.size.y * self.size.z
    }

    #[inline]
    pub fn has_volume(&self) -> bool {
        self.size.x > 0.0 && self.size.y > 0.0 && self.size.z > 0.0
    }

    #[inline]
    pub fn has_surface(&self) -> bool {
        self.size.x > 0.0 || self.size.y > 0.0 || self.size.z > 0.0
    }

    #[inline]
    pub fn is_equal_approx(&self, other: &Self) -> bool {
        self.position.is_equal_approx(other.position) && self.size.is_equal_approx(other.size)
    }

    #[inline]
    pub fn is_same(&self, other: &Self) -> bool {
        self.position.is_same(other.position) && self.size.is_same(other.size)
    }

    #[inline]
    pub fn is_finite(&self) -> bool {
        self.position.is_finite() && self.size.is_finite()
    }

    #[inline]
    pub fn intersects(&self, other: &Self) -> bool {
        if self.position.x >= (other.position.x + other.size.x) {
            return false;
        }
        if (self.position.x + self.size.x) <= other.position.x {
            return false;
        }
        if self.position.y >= (other.position.y + other.size.y) {
            return false;
        }
        if (self.position.y + self.size.y) <= other.position.y {
            return false;
        }
        if self.position.z >= (other.position.z + other.size.z) {
            return false;
        }
        if (self.position.z + self.size.z) <= other.position.z {
            return false;
        }
        true
    }

    #[inline]
    pub fn intersects_inclusive(&self, other: &Self) -> bool {
        if self.position.x > (other.position.x + other.size.x) {
            return false;
        }
        if (self.position.x + self.size.x) < other.position.x {
            return false;
        }
        if self.position.y > (other.position.y + other.size.y) {
            return false;
        }
        if (self.position.y + self.size.y) < other.position.y {
            return false;
        }
        if self.position.z > (other.position.z + other.size.z) {
            return false;
        }
        if (self.position.z + self.size.z) < other.position.z {
            return false;
        }
        true
    }

    #[inline]
    pub fn encloses(&self, other: &Self) -> bool {
        let src_min = self.position;
        let src_max = self.position + self.size;
        let dst_min = other.position;
        let dst_max = other.position + other.size;

        src_min.x <= dst_min.x
            && src_max.x >= dst_max.x
            && src_min.y <= dst_min.y
            && src_max.y >= dst_max.y
            && src_min.z <= dst_min.z
            && src_max.z >= dst_max.z
    }

    pub fn merge_with(&mut self, other: &Self) {
        let beg_1 = self.position;
        let beg_2 = other.position;
        let end_1 = self.size + beg_1;
        let end_2 = other.size + beg_2;

        let min = Vector3::new(
            beg_1.x.min(beg_2.x),
            beg_1.y.min(beg_2.y),
            beg_1.z.min(beg_2.z),
        );
        let max = Vector3::new(
            end_1.x.max(end_2.x),
            end_1.y.max(end_2.y),
            end_1.z.max(end_2.z),
        );

        self.position = min;
        self.size = max - min;
    }

    #[inline]
    pub fn merge(&self, with: &Self) -> Self {
        let mut aabb = *self;
        aabb.merge_with(with);
        aabb
    }

    pub fn intersection(&self, other: &Self) -> Self {
        let src_min = self.position;
        let src_max = self.position + self.size;
        let dst_min = other.position;
        let dst_max = other.position + other.size;

        if src_min.x > dst_max.x || src_max.x < dst_min.x {
            return Self::default();
        }
        let min_x = src_min.x.max(dst_min.x);
        let max_x = src_max.x.min(dst_max.x);

        if src_min.y > dst_max.y || src_max.y < dst_min.y {
            return Self::default();
        }
        let min_y = src_min.y.max(dst_min.y);
        let max_y = src_max.y.min(dst_max.y);

        if src_min.z > dst_max.z || src_max.z < dst_min.z {
            return Self::default();
        }
        let min_z = src_min.z.max(dst_min.z);
        let max_z = src_max.z.min(dst_max.z);

        let min = Vector3::new(min_x, min_y, min_z);
        let max = Vector3::new(max_x, max_y, max_z);
        Self::new(min, max - min)
    }

    #[inline]
    pub fn smits_intersect_ray(&self, from: Vector3, dir: Vector3, t0: Real, t1: Real) -> bool {
        let divx = 1.0 / dir.x;
        let divy = 1.0 / dir.y;
        let divz = 1.0 / dir.z;

        let upbound = self.position + self.size;
        let (mut tmin, mut tmax) = if dir.x >= 0.0 {
            ((self.position.x - from.x) * divx, (upbound.x - from.x) * divx)
        } else {
            ((upbound.x - from.x) * divx, (self.position.x - from.x) * divx)
        };

        let (tymin, tymax) = if dir.y >= 0.0 {
            ((self.position.y - from.y) * divy, (upbound.y - from.y) * divy)
        } else {
            ((upbound.y - from.y) * divy, (self.position.y - from.y) * divy)
        };

        if (tmin > tymax) || (tymin > tmax) {
            return false;
        }
        if tymin > tmin {
            tmin = tymin;
        }
        if tymax < tmax {
            tmax = tymax;
        }

        let (tzmin, tzmax) = if dir.z >= 0.0 {
            ((self.position.z - from.z) * divz, (upbound.z - from.z) * divz)
        } else {
            ((upbound.z - from.z) * divz, (self.position.z - from.z) * divz)
        };

        if (tmin > tzmax) || (tzmin > tmax) {
            return false;
        }
        if tzmin > tmin {
            tmin = tzmin;
        }
        if tzmax < tmax {
            tmax = tzmax;
        }

        (tmin < t1) && (tmax > t0)
    }

    pub fn find_intersects_ray(
        &self,
        from: Vector3,
        dir: Vector3,
        inside: &mut bool,
        intersection_point: Option<&mut Vector3>,
        normal: Option<&mut Vector3>,
    ) -> bool {
        let end = self.position + self.size;
        let mut tmin: Real = -1e20;
        let mut tmax: Real = 1e20;
        let mut axis: usize = 0;

        *inside = false;

        for i in 0..3 {
            let d = dir.get(i);
            let f = from.get(i);
            let p = self.position.get(i);
            let e = end.get(i);

            if d == 0.0 {
                if f < p || f > e {
                    return false;
                }
            } else {
                let mut t1 = (p - f) / d;
                let mut t2 = (e - f) / d;

                if t1 > t2 {
                    std::mem::swap(&mut t1, &mut t2);
                }
                if t1 >= tmin {
                    tmin = t1;
                    axis = i;
                }
                if t2 < tmax {
                    if t2 < 0.0 {
                        return false;
                    }
                    tmax = t2;
                }
                if tmin > tmax {
                    return false;
                }
            }
        }

        *inside = tmin < 0.0;

        if let Some(pt) = intersection_point {
            *pt = from + dir * tmin;
            let border = if dir.get(axis) >= 0.0 {
                self.position.get(axis)
            } else {
                end.get(axis)
            };
            pt.set(axis, border);
        }

        if let Some(n) = normal {
            *n = Vector3::ZERO;
            n.set(axis, if dir.get(axis) >= 0.0 { -1.0 } else { 1.0 });
        }

        true
    }

    pub fn intersects_segment(
        &self,
        from: Vector3,
        to: Vector3,
        intersection_point: Option<&mut Vector3>,
        normal: Option<&mut Vector3>,
    ) -> bool {
        let mut min: Real = 0.0;
        let mut max: Real = 1.0;
        let mut axis: usize = 0;
        let mut sign: Real = 0.0;

        for i in 0..3 {
            let seg_from = from.get(i);
            let seg_to = to.get(i);
            let box_begin = self.position.get(i);
            let box_end = box_begin + self.size.get(i);
            let (cmin, cmax, csign);

            if seg_from < seg_to {
                if seg_from > box_end || seg_to < box_begin {
                    return false;
                }
                let length = seg_to - seg_from;
                cmin = if seg_from < box_begin {
                    (box_begin - seg_from) / length
                } else {
                    0.0
                };
                cmax = if seg_to > box_end {
                    (box_end - seg_from) / length
                } else {
                    1.0
                };
                csign = -1.0;
            } else {
                if seg_to > box_end || seg_from < box_begin {
                    return false;
                }
                let length = seg_to - seg_from;
                cmin = if seg_from > box_end {
                    (box_end - seg_from) / length
                } else {
                    0.0
                };
                cmax = if seg_to < box_begin {
                    (box_begin - seg_from) / length
                } else {
                    1.0
                };
                csign = 1.0;
            }

            if cmin > min {
                min = cmin;
                axis = i;
                sign = csign;
            }
            if cmax < max {
                max = cmax;
            }
            if max < min {
                return false;
            }
        }

        let rel = to - from;

        if let Some(n) = normal {
            let mut norm = Vector3::ZERO;
            norm.set(axis, sign);
            *n = norm;
        }

        if let Some(pt) = intersection_point {
            *pt = from + rel * min;
        }

        true
    }

    pub fn intersects_plane(&self, plane: &Plane) -> bool {
        let points = [
            Vector3::new(self.position.x, self.position.y, self.position.z),
            Vector3::new(self.position.x, self.position.y, self.position.z + self.size.z),
            Vector3::new(self.position.x, self.position.y + self.size.y, self.position.z),
            Vector3::new(self.position.x, self.position.y + self.size.y, self.position.z + self.size.z),
            Vector3::new(self.position.x + self.size.x, self.position.y, self.position.z),
            Vector3::new(self.position.x + self.size.x, self.position.y, self.position.z + self.size.z),
            Vector3::new(self.position.x + self.size.x, self.position.y + self.size.y, self.position.z),
            Vector3::new(
                self.position.x + self.size.x,
                self.position.y + self.size.y,
                self.position.z + self.size.z,
            ),
        ];

        let mut over = false;
        let mut under = false;

        for pt in &points {
            if plane.distance_to(*pt) > 0.0 {
                over = true;
            } else {
                under = true;
            }
        }

        under && over
    }

    pub fn intersects_convex_shape(&self, planes: &[Plane], points: &[Vector3]) -> bool {
        let half_extents = self.size * 0.5;
        let ofs = self.position + half_extents;

        for p in planes {
            let mut point = Vector3::new(
                if p.normal.x > 0.0 { -half_extents.x } else { half_extents.x },
                if p.normal.y > 0.0 { -half_extents.y } else { half_extents.y },
                if p.normal.z > 0.0 { -half_extents.z } else { half_extents.z },
            );
            point += ofs;
            if p.is_point_over(point) {
                return false;
            }
        }

        let mut bad_point_counts_positive = [0usize; 3];
        let mut bad_point_counts_negative = [0usize; 3];

        for k in 0..3 {
            for pt in points {
                if pt.get(k) > ofs.get(k) + half_extents.get(k) {
                    bad_point_counts_positive[k] += 1;
                }
                if pt.get(k) < ofs.get(k) - half_extents.get(k) {
                    bad_point_counts_negative[k] += 1;
                }
            }

            if bad_point_counts_negative[k] == points.len()
                || bad_point_counts_positive[k] == points.len()
            {
                return false;
            }
        }

        true
    }

    pub fn inside_convex_shape(&self, planes: &[Plane]) -> bool {
        let half_extents = self.size * 0.5;
        let ofs = self.position + half_extents;

        for p in planes {
            let mut point = Vector3::new(
                if p.normal.x < 0.0 { -half_extents.x } else { half_extents.x },
                if p.normal.y < 0.0 { -half_extents.y } else { half_extents.y },
                if p.normal.z < 0.0 { -half_extents.z } else { half_extents.z },
            );
            point += ofs;
            if p.is_point_over(point) {
                return false;
            }
        }

        true
    }

    #[inline]
    pub fn has_point(&self, point: Vector3) -> bool {
        point.x >= self.position.x
            && point.y >= self.position.y
            && point.z >= self.position.z
            && point.x <= self.position.x + self.size.x
            && point.y <= self.position.y + self.size.y
            && point.z <= self.position.z + self.size.z
    }

    #[inline]
    pub fn get_support(&self, dir: Vector3) -> Vector3 {
        let mut support = self.position;
        if dir.x > 0.0 {
            support.x += self.size.x;
        }
        if dir.y > 0.0 {
            support.y += self.size.y;
        }
        if dir.z > 0.0 {
            support.z += self.size.z;
        }
        support
    }

    pub fn get_longest_axis(&self) -> Vector3 {
        let mut axis = Vector3::new(1.0, 0.0, 0.0);
        let mut max_size = self.size.x;

        if self.size.y > max_size {
            axis = Vector3::new(0.0, 1.0, 0.0);
            max_size = self.size.y;
        }
        if self.size.z > max_size {
            axis = Vector3::new(0.0, 0.0, 1.0);
        }
        axis
    }

    pub fn get_longest_axis_index(&self) -> i32 {
        let mut axis = 0;
        let mut max_size = self.size.x;

        if self.size.y > max_size {
            axis = 1;
            max_size = self.size.y;
        }
        if self.size.z > max_size {
            axis = 2;
        }
        axis
    }

    #[inline]
    pub fn get_longest_axis_size(&self) -> Real {
        self.size.x.max(self.size.y).max(self.size.z)
    }

    pub fn get_shortest_axis(&self) -> Vector3 {
        let mut axis = Vector3::new(1.0, 0.0, 0.0);
        let mut min_size = self.size.x;

        if self.size.y < min_size {
            axis = Vector3::new(0.0, 1.0, 0.0);
            min_size = self.size.y;
        }
        if self.size.z < min_size {
            axis = Vector3::new(0.0, 0.0, 1.0);
        }
        axis
    }

    pub fn get_shortest_axis_index(&self) -> i32 {
        let mut axis = 0;
        let mut min_size = self.size.x;

        if self.size.y < min_size {
            axis = 1;
            min_size = self.size.y;
        }
        if self.size.z < min_size {
            axis = 2;
        }
        axis
    }

    #[inline]
    pub fn get_shortest_axis_size(&self) -> Real {
        self.size.x.min(self.size.y).min(self.size.z)
    }

    #[inline]
    pub fn grow_by(&mut self, amount: Real) {
        self.position.x -= amount;
        self.position.y -= amount;
        self.position.z -= amount;
        self.size.x += 2.0 * amount;
        self.size.y += 2.0 * amount;
        self.size.z += 2.0 * amount;
    }

    #[inline]
    pub fn grow(&self, by: Real) -> Self {
        let mut aabb = *self;
        aabb.grow_by(by);
        aabb
    }

    pub fn get_edge(&self, edge: i32) -> Option<(Vector3, Vector3)> {
        let p = self.position;
        let s = self.size;
        let res = match edge {
            0 => (Vector3::new(p.x + s.x, p.y, p.z), Vector3::new(p.x, p.y, p.z)),
            1 => (Vector3::new(p.x + s.x, p.y, p.z + s.z), Vector3::new(p.x + s.x, p.y, p.z)),
            2 => (Vector3::new(p.x, p.y, p.z + s.z), Vector3::new(p.x + s.x, p.y, p.z + s.z)),
            3 => (Vector3::new(p.x, p.y, p.z), Vector3::new(p.x, p.y, p.z + s.z)),
            4 => (Vector3::new(p.x, p.y + s.y, p.z), Vector3::new(p.x + s.x, p.y + s.y, p.z)),
            5 => (Vector3::new(p.x + s.x, p.y + s.y, p.z), Vector3::new(p.x + s.x, p.y + s.y, p.z + s.z)),
            6 => (Vector3::new(p.x + s.x, p.y + s.y, p.z + s.z), Vector3::new(p.x, p.y + s.y, p.z + s.z)),
            7 => (Vector3::new(p.x, p.y + s.y, p.z + s.z), Vector3::new(p.x, p.y + s.y, p.z)),
            8 => (Vector3::new(p.x, p.y, p.z + s.z), Vector3::new(p.x, p.y + s.y, p.z + s.z)),
            9 => (Vector3::new(p.x, p.y, p.z), Vector3::new(p.x, p.y + s.y, p.z)),
            10 => (Vector3::new(p.x + s.x, p.y, p.z), Vector3::new(p.x + s.x, p.y + s.y, p.z)),
            11 => (Vector3::new(p.x + s.x, p.y, p.z + s.z), Vector3::new(p.x + s.x, p.y + s.y, p.z + s.z)),
            _ => return None,
        };
        Some(res)
    }

    #[inline]
    pub fn get_endpoint(&self, point: i32) -> Option<Vector3> {
        let p = self.position;
        let s = self.size;
        let res = match point {
            0 => Vector3::new(p.x, p.y, p.z),
            1 => Vector3::new(p.x, p.y, p.z + s.z),
            2 => Vector3::new(p.x, p.y + s.y, p.z),
            3 => Vector3::new(p.x, p.y + s.y, p.z + s.z),
            4 => Vector3::new(p.x + s.x, p.y, p.z),
            5 => Vector3::new(p.x + s.x, p.y, p.z + s.z),
            6 => Vector3::new(p.x + s.x, p.y + s.y, p.z),
            7 => Vector3::new(p.x + s.x, p.y + s.y, p.z + s.z),
            _ => return None,
        };
        Some(res)
    }

    #[inline]
    pub fn expand_to(&mut self, vector: Vector3) {
        let mut begin = self.position;
        let mut end = self.position + self.size;

        if vector.x < begin.x {
            begin.x = vector.x;
        }
        if vector.y < begin.y {
            begin.y = vector.y;
        }
        if vector.z < begin.z {
            begin.z = vector.z;
        }

        if vector.x > end.x {
            end.x = vector.x;
        }
        if vector.y > end.y {
            end.y = vector.y;
        }
        if vector.z > end.z {
            end.z = vector.z;
        }

        self.position = begin;
        self.size = end - begin;
    }

    #[inline]
    pub fn expand(&self, vector: Vector3) -> Self {
        let mut aabb = *self;
        aabb.expand_to(vector);
        aabb
    }

    #[inline]
    pub fn project_range_in_plane(&self, plane: &Plane) -> (Real, Real) {
        let half_extents = self.size * 0.5;
        let center = self.position + half_extents;
        let length = plane.normal.abs().dot(half_extents);
        let distance = plane.distance_to(center);
        (distance - length, distance + length)
    }

    #[inline]
    pub fn abs(&self) -> Self {
        Self::new(self.position + self.size.minf(0.0), self.size.abs())
    }

    #[inline]
    pub fn quantize(&mut self, unit: Real) {
        self.size += self.position;

        self.position.x -= fposmodp(self.position.x, unit);
        self.position.y -= fposmodp(self.position.y, unit);
        self.position.z -= fposmodp(self.position.z, unit);

        self.size.x -= fposmodp(self.size.x, unit);
        self.size.y -= fposmodp(self.size.y, unit);
        self.size.z -= fposmodp(self.size.z, unit);

        self.size.x += unit;
        self.size.y += unit;
        self.size.z += unit;

        self.size -= self.position;
    }

    #[inline]
    pub fn quantized(&self, unit: Real) -> Self {
        let mut ret = *self;
        ret.quantize(unit);
        ret
    }
}

// ============================================================================
// C FFI Bridge для постепенной миграции C++ модулей Godot
// ============================================================================

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_get_volume(aabb: *const Aabb) -> Real {
    (*aabb).get_volume()
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_is_equal_approx(a: *const Aabb, b: *const Aabb) -> bool {
    (*a).is_equal_approx(&*b)
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_is_same(a: *const Aabb, b: *const Aabb) -> bool {
    (*a).is_same(&*b)
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_is_finite(aabb: *const Aabb) -> bool {
    (*aabb).is_finite()
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_intersects(a: *const Aabb, b: *const Aabb) -> bool {
    (*a).intersects(&*b)
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_intersects_inclusive(a: *const Aabb, b: *const Aabb) -> bool {
    (*a).intersects_inclusive(&*b)
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_encloses(a: *const Aabb, b: *const Aabb) -> bool {
    (*a).encloses(&*b)
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_merge_with(aabb: *mut Aabb, other: *const Aabb) {
    (*aabb).merge_with(&*other);
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_intersection(a: *const Aabb, b: *const Aabb) -> Aabb {
    (*a).intersection(&*b)
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_smits_intersect_ray(
    aabb: *const Aabb,
    from: Vector3,
    dir: Vector3,
    t0: Real,
    t1: Real,
) -> bool {
    (*aabb).smits_intersect_ray(from, dir, t0, t1)
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_find_intersects_ray(
    aabb: *const Aabb,
    from: Vector3,
    dir: Vector3,
    r_inside: *mut bool,
    r_intersection_point: *mut Vector3,
    r_normal: *mut Vector3,
) -> bool {
    (*aabb).find_intersects_ray(
        from,
        dir,
        &mut *r_inside,
        r_intersection_point.as_mut(),
        r_normal.as_mut(),
    )
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_intersects_segment(
    aabb: *const Aabb,
    from: Vector3,
    to: Vector3,
    r_intersection_point: *mut Vector3,
    r_normal: *mut Vector3,
) -> bool {
    (*aabb).intersects_segment(
        from,
        to,
        r_intersection_point.as_mut(),
        r_normal.as_mut(),
    )
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_intersects_plane(aabb: *const Aabb, plane: *const Plane) -> bool {
    (*aabb).intersects_plane(&*plane)
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_intersects_convex_shape(
    aabb: *const Aabb,
    planes: *const Plane,
    plane_count: i32,
    points: *const Vector3,
    point_count: i32,
) -> bool {
    let planes_slice = if planes.is_null() || plane_count <= 0 {
        &[]
    } else {
        std::slice::from_raw_parts(planes, plane_count as usize)
    };
    let points_slice = if points.is_null() || point_count <= 0 {
        &[]
    } else {
        std::slice::from_raw_parts(points, point_count as usize)
    };
    (*aabb).intersects_convex_shape(planes_slice, points_slice)
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_inside_convex_shape(
    aabb: *const Aabb,
    planes: *const Plane,
    plane_count: i32,
) -> bool {
    let planes_slice = if planes.is_null() || plane_count <= 0 {
        &[]
    } else {
        std::slice::from_raw_parts(planes, plane_count as usize)
    };
    (*aabb).inside_convex_shape(planes_slice)
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_has_point(aabb: *const Aabb, point: Vector3) -> bool {
    (*aabb).has_point(point)
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_get_support(aabb: *const Aabb, dir: Vector3) -> Vector3 {
    (*aabb).get_support(dir)
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_get_longest_axis(aabb: *const Aabb) -> Vector3 {
    (*aabb).get_longest_axis()
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_get_longest_axis_index(aabb: *const Aabb) -> i32 {
    (*aabb).get_longest_axis_index()
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_get_longest_axis_size(aabb: *const Aabb) -> Real {
    (*aabb).get_longest_axis_size()
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_get_shortest_axis(aabb: *const Aabb) -> Vector3 {
    (*aabb).get_shortest_axis()
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_get_shortest_axis_index(aabb: *const Aabb) -> i32 {
    (*aabb).get_shortest_axis_index()
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_get_shortest_axis_size(aabb: *const Aabb) -> Real {
    (*aabb).get_shortest_axis_size()
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_grow_by(aabb: *mut Aabb, amount: Real) {
    (*aabb).grow_by(amount);
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_get_edge(
    aabb: *const Aabb,
    edge: i32,
    r_from: *mut Vector3,
    r_to: *mut Vector3,
) -> bool {
    if let Some((from, to)) = (*aabb).get_edge(edge) {
        if !r_from.is_null() {
            *r_from = from;
        }
        if !r_to.is_null() {
            *r_to = to;
        }
        true
    } else {
        false
    }
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_get_endpoint(
    aabb: *const Aabb,
    point: i32,
    r_endpoint: *mut Vector3,
) -> bool {
    if let Some(ep) = (*aabb).get_endpoint(point) {
        if !r_endpoint.is_null() {
            *r_endpoint = ep;
        }
        true
    } else {
        false
    }
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_expand_to(aabb: *mut Aabb, vector: Vector3) {
    (*aabb).expand_to(vector);
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_project_range_in_plane(
    aabb: *const Aabb,
    plane: *const Plane,
    r_min: *mut Real,
    r_max: *mut Real,
) {
    let (min, max) = (*aabb).project_range_in_plane(&*plane);
    if !r_min.is_null() {
        *r_min = min;
    }
    if !r_max.is_null() {
        *r_max = max;
    }
}

#[no_mangle]
pub unsafe extern "C" fn godot_aabb_quantize(aabb: *mut Aabb, unit: Real) {
    (*aabb).quantize(unit);
}
