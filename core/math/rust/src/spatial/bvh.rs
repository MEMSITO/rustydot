//**************************************************************************
//  bvh.rs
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

//! Leaf partitioning and batched plane tests for the engine's 3D BVH.
//! The generic C++ tree and its user-data ownership remain unchanged.

use crate::{plane::Plane, vector3::Vector3};

/// Same representation as BVH_ABB<AABB, Vector3>.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Abb {
    pub min: Vector3,
    pub neg_max: Vector3,
}

impl Abb {
    fn half_center(self) -> (Vector3, Vector3) {
        let half = (-self.neg_max - self.min) * 0.5;
        (half, self.min + half)
    }

    /// True only when the plane cuts the box, including the original
    /// asymmetric handling of points lying exactly on the plane.
    pub fn intersects_plane(self, plane: &Plane) -> bool {
        let (half, center) = self.half_center();
        let n = plane.normal;
        let offset = Vector3::new(
            if n.x < 0.0 { -half.x } else { half.x },
            if n.y < 0.0 { -half.y } else { half.y },
            if n.z < 0.0 { -half.z } else { half.z },
        );
        plane.is_point_over(offset + center) && !plane.is_point_over(-offset + center)
    }

    pub fn cutting_planes<'a>(self, planes: &'a [Plane]) -> impl Iterator<Item = u32> + 'a {
        planes.iter().enumerate().filter_map(move |(i, plane)| {
            self.intersects_plane(plane).then_some(i as u32)
        })
    }

    pub fn intersects_selected_planes(self, planes: &[Plane], ids: &[u32]) -> bool {
        let (half, center) = self.half_center();
        ids.iter().all(|&i| {
            let Some(plane) = planes.get(i as usize) else { return false; };
            let n = plane.normal;
            let point = Vector3::new(
                if n.x > 0.0 { -half.x } else { half.x },
                if n.y > 0.0 { -half.y } else { half.y },
                if n.z > 0.0 { -half.z } else { half.z },
            ) + center;
            !plane.is_point_over(point)
        })
    }
}

fn move_one(a: &mut Vec<u16>, b: &mut Vec<u16>, index: usize) {
    b.push(a.swap_remove(index));
}

fn split_axis(a: &mut Vec<u16>, b: &mut Vec<u16>, bounds: &[Abb], center: Vector3, axis: usize) {
    let mut i = 0;
    while i < a.len() {
        if bounds[a[i] as usize].min.get(axis) > center.get(axis) {
            move_one(a, b, i);
        } else {
            i += 1;
        }
    }
}

/// Reproduce BVH_Tree's swap-remove ordering, longest-axis attempt, alternate
/// axis search and final one-item fallback. Input bounds and group IDs are
/// validated before the caller's output buffers are modified.
pub fn partition(bounds: &[Abb], input: &[u16], center: Vector3, order: [usize; 3], max_items: usize)
    -> Option<(Vec<u16>, Vec<u16>)> {
    if input.len() < 2 || input.iter().any(|&i| i as usize >= bounds.len()) || order.iter().any(|&i| i >= 3) {
        return None;
    }
    let mut a = input.to_vec();
    let mut b = Vec::with_capacity(input.len());
    if max_items < 4 {
        move_one(&mut a, &mut b, 0);
        return Some((a, b));
    }
    split_axis(&mut a, &mut b, bounds, center, order[0]);
    let first_min = a.len().min(b.len());
    if first_min < max_items / 4 {
        a.append(&mut b);
        let mut best = 0;
        let mut best_min = first_min;
        for axis in 1..3 {
            let coord = order[axis];
            let count = a.iter().filter(|&&i| bounds[i as usize].min.get(coord) > center.get(coord)).count();
            let min = count.min(a.len() - count);
            if min > best_min {
                best = axis;
                best_min = min;
            }
        }
        if best_min > 0 {
            split_axis(&mut a, &mut b, bounds, center, order[best]);
        }
    }
    if b.is_empty() { move_one(&mut a, &mut b, 0); }
    if a.is_empty() { move_one(&mut b, &mut a, 0); }
    Some((a, b))
}

#[path = "../ffi/bvh.rs"]
pub mod ffi;
pub use self::ffi::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math_defs::Real;
    fn abb(x: Real, y: Real) -> Abb {
        Abb { min: Vector3::new(x, y, 0.0), neg_max: -Vector3::new(x + 1.0, y + 1.0, 1.0) }
    }
    #[test]
    fn partition_preserves_swap_remove_order() {
        let bounds = [abb(-1.0,0.0), abb(1.0,0.0), abb(2.0,0.0), abb(-2.0,0.0), abb(3.0,0.0)];
        let (a,b) = partition(&bounds, &[0,1,2,3,4], Vector3::ZERO, [0,1,2], 4).unwrap();
        assert_eq!(a, vec![0,3]);
        assert_eq!(b, vec![1,4,2]);
    }
    #[test]
    fn alternate_axis_and_degenerate_split() {
        let bounds = [abb(0.0,-2.0), abb(0.0,1.0), abb(0.0,-1.0), abb(0.0,2.0)];
        let (a,b) = partition(&bounds, &[0,1,2,3], Vector3::ZERO, [0,1,2], 4).unwrap();
        assert_eq!(a, vec![0,2]);
        assert_eq!(b, vec![1,3]);
        let (a,b) = partition(&[bounds[0];4], &[0,1,2,3], Vector3::ZERO, [0,1,2], 4).unwrap();
        assert_eq!(a, vec![3,1,2]);
        assert_eq!(b, vec![0]);
        assert!(partition(&bounds, &[0,7], Vector3::ZERO, [0,1,2], 4).is_none());
    }
    #[test]
    fn cutting_plane_and_selected_planes() {
        let bounds = abb(0.0,0.0);
        let planes = [Plane::new(1.0,0.0,0.0,0.5), Plane::new(1.0,0.0,0.0,-1.0), Plane::new(1.0,0.0,0.0,2.0)];
        assert_eq!(bounds.cutting_planes(&planes).collect::<Vec<_>>(), vec![0]);
        assert!(bounds.intersects_selected_planes(&planes, &[0,2]));
        assert!(!bounds.intersects_selected_planes(&planes, &[1]));
    }
}
