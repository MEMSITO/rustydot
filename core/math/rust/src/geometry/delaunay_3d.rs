//**************************************************************************
//  delaunay_3d.rs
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

//! Bowyer-Watson topology and acceleration grid. The sphere representation is
//! generic: the C++ adapter uses the original R128 arithmetic without loss.
use crate::vector3::Vector3;
use crate::vector3i::Vector3i;
use crate::plane::{ClockDirection, Plane};
use std::collections::{BTreeMap, HashMap};

pub const GRID_SIZE: usize = 16;
const GRID_CELLS: usize = GRID_SIZE * GRID_SIZE * GRID_SIZE;
const FACES: [[usize;3];4] = [[0,1,2],[0,1,3],[0,2,3],[1,2,3]];

#[derive(Clone, Copy, Debug)]
pub struct GridBounds {
    pub min: [i32;3],
    pub max: [i32;3],
}
impl GridBounds {
    pub const FULL: Self = Self { min: [0;3], max: [(GRID_SIZE-1) as i32;3] };
    fn cells(self, mut f: impl FnMut(usize)) {
        if (0..3).any(|i| self.min[i] < 0 || self.max[i] >= GRID_SIZE as i32 || self.min[i] > self.max[i]) { return; }
        for x in self.min[0]..=self.max[0] {
            for y in self.min[1]..=self.max[1] {
                for z in self.min[2]..=self.max[2] { f(cell([x,y,z])); }
            }
        }
    }
}
fn cell(p: [i32;3]) -> usize {
    (p[0] as usize * GRID_SIZE + p[1] as usize) * GRID_SIZE + p[2] as usize
}
struct Simplex<S> { points: [u32;4], sphere: S, bounds: GridBounds }

/// Face order matches Delaunay3D: duplicate faces are marked bad, not erased;
/// the first occurrence determines insertion order.
#[derive(Default)]
struct Cavity {
    faces: Vec<([u32;3], bool)>,
    index: HashMap<[u32;3],usize>,
}
impl Cavity {
    fn add(&mut self, simplex: [u32;4]) {
        for [a,b,c] in FACES {
            let mut face = [simplex[a],simplex[b],simplex[c]];
            face.sort_unstable();
            if let Some(&id) = self.index.get(&face) { self.faces[id].1 = true; }
            else { self.index.insert(face,self.faces.len()); self.faces.push((face,false)); }
        }
    }
}

pub fn is_coplanar(points: &[Vector3], simplex: [u32;4]) -> bool {
    let p = simplex.map(|i| points[i as usize]);
    (0..4).any(|i| {
        let plane = Plane::from_points(p[i],p[(i+1)%4],p[(i+2)%4],ClockDirection::Clockwise);
        (plane.distance_to(p[(i+3)%4]).abs() as f64) < 0.001
    })
}

/// `points` contains the quantized input followed by the four bounding
/// vertices. Sphere computation, containment and bounds are supplied by the
/// caller; Rust owns the live tetrahedra, cavity and ordered grid membership.
/// The order of output simplices matches insertion order in the C++ List.
pub fn tetrahedralize_topology<S>(
    points: &[Vector3], original: &[Vector3], positions: &[Vector3i],
    mut make: impl FnMut([u32;4], bool) -> Option<(S,GridBounds)>,
    mut contains: impl FnMut(&S,u32) -> bool,
) -> Option<Vec<[u32;4]>> {
    let count = original.len();
    if count < 4 { return Some(Vec::new()); }
    if count > (u32::MAX-4) as usize || points.len() != count.checked_add(4)? || positions.len() != count { return None; }
    let n = count as u32;
    let root_ids = [n,n+1,n+2,n+3];
    let (root,_) = make(root_ids,true)?;
    let mut grid: Vec<Vec<usize>> = (0..GRID_CELLS).map(|_|vec![0]).collect();
    let mut live = BTreeMap::new();
    live.insert(0,Simplex { points: root_ids, sphere: root, bounds: GridBounds::FULL });
    let mut next_id = 1_usize;
    for i in 0..count {
        // Preserve the original last-occurrence rule for quantized duplicates.
        if points[i+1..count].contains(&points[i]) { continue; }
        let p = positions[i];
        let pos = [p.x,p.y,p.z];
        if pos.iter().any(|&v| v < 0 || v >= GRID_SIZE as i32) { return None; }
        let candidates = grid[cell(pos)].clone();
        let mut cavity = Cavity::default();
        for id in candidates {
            let remove = contains(&live.get(&id)?.sphere,i as u32);
            if !remove { continue; }
            let simplex = live.remove(&id)?;
            cavity.add(simplex.points);
            simplex.bounds.cells(|c| grid[c].retain(|&v| v != id));
            // Sphere is dropped here, before replacement simplices are created.
        }
        for (face,bad) in cavity.faces {
            if bad { continue; }
            let ids = [face[0],face[1],face[2],i as u32];
            let (sphere,bounds) = make(ids,false)?;
            let id = next_id;
            next_id = next_id.checked_add(1)?;
            bounds.cells(|c|grid[c].push(id));
            live.insert(id,Simplex { points: ids, sphere, bounds });
        }
    }
    Some(live.values().filter_map(|s| {
        if s.points.iter().any(|&i| i >= n) || is_coplanar(original,s.points) { None }
        else { Some(s.points) }
    }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cavity_order_and_shared_face() {
        let mut cavity=Cavity::default();
        cavity.add([0,1,2,3]);
        cavity.add([2,1,0,4]);
        let boundary:Vec<_>=cavity.faces.into_iter().filter_map(|(face,bad)|(!bad).then_some(face)).collect();
        assert_eq!(boundary,vec![[0,1,3],[0,2,3],[1,2,3],[1,2,4],[0,2,4],[0,1,4]]);
    }
    #[test]
    fn grid_bounds_and_coplanar() {
        let mut cells=Vec::new();
        GridBounds{min:[1,2,3],max:[2,2,3]}.cells(|c|cells.push(c));
        assert_eq!(cells,vec![cell([1,2,3]),cell([2,2,3])]);
        let p=[Vector3::ZERO,Vector3::new(1.0,0.0,0.0),Vector3::new(0.0,1.0,0.0),Vector3::new(0.0,0.0,1.0)];
        assert!(!is_coplanar(&p,[0,1,2,3]));
        assert!(is_coplanar(&p,[0,1,2,2]));
    }
    #[test]
    fn tetrahedralize_one_tetrahedron() {
        let original=[Vector3::ZERO,Vector3::new(1.0,0.0,0.0),Vector3::new(0.0,1.0,0.0),Vector3::new(0.0,0.0,1.0)];
        let mut points=original.to_vec();
        let center=Vector3::new(0.5,0.5,0.5);
        for dir in [Vector3::new(0.0,1.0,0.0),Vector3::new(0.0,-1.0,1.0),Vector3::new(1.0,-1.0,-1.0),Vector3::new(-1.0,-1.0,-1.0)] { points.push(center+dir*141.421356); }
        let pos=[Vector3i::new(0,0,0);4];
        // Test the generic topology with an independent floating point sphere
        // predicate. Production uses the original C++ R128 sphere predicate.
        let make=|ids:[u32;4],_root:bool| {
            let [a,b,c,d]=ids.map(|i|points[i as usize]);
            let (x,y,z)=(b-a,c-a,d-a);
            let den=2.0*x.dot(y.cross(z));
            let offset=(y.cross(z)*x.length_squared()+z.cross(x)*y.length_squared()+x.cross(y)*z.length_squared())/den;
            Some(((a+offset,offset.length_squared()),GridBounds::FULL))
        };
        let mut result=tetrahedralize_topology(&points,&original,&pos,make,|(c,r2),i|(points[i as usize]-*c).length_squared()<*r2-1e-10).unwrap();
        assert_eq!(result.len(),1);
        result[0].sort_unstable();
        assert_eq!(result[0],[0,1,2,3]);
    }
}

#[path = "../ffi/delaunay_3d.rs"]
pub mod ffi;
