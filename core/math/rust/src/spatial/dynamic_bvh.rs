//**************************************************************************
//  dynamic_bvh.rs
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

/**************************************************************************/
/*  dynamic_bvh.h                                                         */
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

// Based on bullet Dbvh

/*
Bullet Continuous Collision Detection and Physics Library
Copyright (c) 2003-2013 Erwin Coumans  http://bulletphysics.org

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/

///DynamicBVH implementation by Nathanael Presson
// The DynamicBVH class implements a fast dynamic bounding volume tree based on axis aligned bounding boxes (aabb tree).

// Altered Rust numerical kernels.
use crate::{math_defs::Real, vector3::Vector3};
fn min(a:Real,b:Real)->Real {if a<b {a}else{b}}
fn max(a:Real,b:Real)->Real {if a>b {a}else{b}}


/// A box represented by its two corners (not position and size).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Volume { pub min: Vector3, pub max: Vector3 }
impl Volume {
    pub fn contains(self, other: Self) -> bool {
        let (a,b,c,d)=(self.min,self.max,other.min,other.max);
        a.x<=c.x && a.y<=c.y && a.z<=c.z && b.x>=d.x && b.y>=d.y && b.z>=d.z
    }
    pub fn intersects(self, other: Self) -> bool {
        let (a,b,c,d)=(self.min,self.max,other.min,other.max);
        a.x<=d.x && b.x>=c.x && a.y<=d.y && b.y>=c.y && a.z<=d.z && b.z>=c.z
    }
    pub fn merge(self, other: Self) -> Self {
        let (a,b,c,d)=(self.min,self.max,other.min,other.max);
        Self { min: Vector3::new(min(a.x,c.x),min(a.y,c.y),min(a.z,c.z)), max: Vector3::new(max(b.x,d.x),max(b.y,d.y),max(b.z,d.z)) }
    }
    pub fn size(self) -> Real { let e=self.max-self.min; e.x*e.y*e.z+e.x+e.y+e.z }
    pub fn proximity(self, other: Self) -> Real { let d=(self.min+self.max)-(other.min+other.max); d.x.abs()+d.y.abs()+d.z.abs() }
    pub fn select(self, b: Self, c: Self, tie: &mut u32) -> i32 {
        let a=self.proximity(b); let b=self.proximity(c);
        if a==b {*tie=tie.wrapping_mul(1664525); ((*tie%48271)&1) as i32} else if a<b {0} else {1}
    }
}

#[cfg(test)] mod tests {use super::*; #[test] fn touching(){let a=Vector3::new(0.0,0.0,0.0);let b=Vector3::new(1.0,1.0,1.0);let c=Vector3::new(2.0,2.0,2.0);assert!(unsafe{godot_bvh_intersects(&a,&b,&b,&c)});assert!(!unsafe{godot_bvh_contains(&a,&b,&b,&c)});} }

#[path = "../ffi/dynamic_bvh.rs"]
pub mod ffi;
pub use self::ffi::*;


/// Layout of an engine node. Leaves use children[0] as opaque user data.
/// Allocation remains in the engine's PagedAllocator to keep IDs and the
/// address-based incremental rotation rule stable.
#[repr(C)]
pub struct TreeNode {
    pub volume: Volume,
    pub parent: *mut TreeNode,
    pub children: [*mut TreeNode; 2],
}

impl Volume {
    pub fn center(self) -> Vector3 { (self.min + self.max) / 2.0 }
}

/// Choose the first axis with the most balanced split, as in the original DBVT.
pub fn best_split_axis(volumes: &[Volume], origin: Vector3) -> Option<usize> {
    let axes = [Vector3::new(1.0,0.0,0.0), Vector3::new(0.0,1.0,0.0), Vector3::new(0.0,0.0,1.0)];
    let mut counts = [[0usize; 2]; 3];
    for volume in volumes {
        let delta = volume.center() - origin;
        for (axis, vector) in axes.iter().enumerate() {
            counts[axis][usize::from(delta.dot(*vector) > 0.0)] += 1;
        }
    }
    let mut best = None;
    let mut imbalance = volumes.len();
    for (axis, count) in counts.iter().enumerate() {
        let difference = count[0].abs_diff(count[1]);
        if count[0] != 0 && count[1] != 0 && difference < imbalance {
            best = Some(axis);
            imbalance = difference;
        }
    }
    best
}

/// First pair with the least merged volume metric. Stable tie selection.
pub fn best_merge_pair(volumes: &[Volume]) -> Option<(usize, usize)> {
    if volumes.len() < 2 { return None; }
    let mut best = (0, 1);
    let mut score = Real::INFINITY;
    for i in 0..volumes.len() {
        for j in i+1..volumes.len() {
            let size = volumes[i].merge(volumes[j]).size();
            if size < score { score = size; best = (i, j); }
        }
    }
    Some(best)
}

#[cfg(test)]
mod topology_tests {
    use super::*;
    fn point(x: Real, y: Real) -> Volume {
        let p = Vector3::new(x,y,0.0); Volume { min: p, max: p }
    }
    #[test]
    fn first_pair_and_first_balanced_axis() {
        let v = [point(-1.0,-1.0), point(1.0,1.0), point(1.0,-1.0), point(-1.0,1.0)];
        assert_eq!(best_split_axis(&v, Vector3::ZERO), Some(0));
        assert_eq!(best_merge_pair(&v), Some((0,2)));
        assert_eq!(best_split_axis(&[v[0]; 3], v[0].center()), None);
    }
}
