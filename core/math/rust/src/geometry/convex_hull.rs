//**************************************************************************
//  convex_hull.rs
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
/*  convex_hull.cpp                                                       */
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

/*
 * Based on Godot's patched VHACD-version of Bullet's btConvexHullComputer.
 * See /thirdparty/vhacd/btConvexHullComputer.cpp at 64403ddcab9f1dca2408f0a412a22d899708bbb1
 * In turn, based on /src/LinearMath/btConvexHullComputer.cpp in <https://github.com/bulletphysics/bullet3>
 * at 73b217fb07e7e3ce126caeb28ab3c9ddd0718467
 *
 * Changes:
 * - int32_t is consistently used instead of int in some cases
 * - integrated patch db0d6c92927f5a1358b887f2645c11f3014f0e8a from Bullet (CWE-190 integer overflow in btConvexHullComputer)
 * - adapted to Godot's code style
 * - replaced Bullet's types (e.g. vectors) with Godot's
 * - replaced custom Pool implementation with PagedAllocator
 */

/*
Copyright (c) 2011 Ole Kniemeyer, MAXON, www.maxon.net

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/

// Altered Rust implementation of arithmetic primitives.


fn wide_product(a:[u64;2], b:[u64;2])->[u64;4] {
    let mut out=[0u64;4];
    for i in 0..2 { let mut carry=0u128; for j in 0..2 {
        let v=a[i] as u128*b[j] as u128+out[i+j] as u128+carry;
        out[i+j]=v as u64; carry=v>>64;
    } out[i+2]=carry as u64; }
    out
}

#[cfg(test)] mod tests { use super::*;
 #[test] fn wide_max(){assert_eq!(wide_product([u64::MAX;2],[u64::MAX;2]),[1,0,u64::MAX-1,u64::MAX]);}
 #[test] fn signed_mul(){let(mut lo,mut hi)=(0,0);unsafe{godot_hull_mul_signed(-3,7,&mut lo,&mut hi)};assert_eq!(lo,(-21i64) as u64);assert_eq!(hi,u64::MAX);}
}

#[path = "../ffi/convex_hull.rs"]
pub mod ffi;
pub use self::ffi::*;

use crate::aabb::Aabb;
use crate::geometry_3d::{MeshData,MeshFace,MeshEdge};
use crate::plane::{ClockDirection,Plane};
use crate::vector3::Vector3;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QuantizedPoint { pub x:i32, pub y:i32, pub z:i32, pub index:i32 }

pub struct QuantizedHull {
    pub center:Vector3,
    pub scaling:Vector3,
    pub axes:[i32;3], // min, med, max
    pub points:Vec<QuantizedPoint>,
}

/// Quantization from Bullet/Godot. Sorting stays in C++ to preserve tie
/// ordering of the original introsort, particularly quantized duplicates.
pub fn quantize_points(input:&[Vector3])->Option<QuantizedHull> {
    if input.is_empty() || input.len()>i32::MAX as usize {return None;}
    let mut bounds=Aabb::new(input[0],Vector3::ZERO);
    for &p in &input[1..] {bounds.expand_to(p);}
    let s=bounds.size;
    // Match Vector3::min_axis_index/max_axis_index's asymmetric ties.
    let max=if s.x<s.y {if s.y<s.z {2}else{1}} else if s.x<s.z {2}else{0};
    let mut min=if s.x<s.y {if s.x<s.z {0}else{2}} else if s.y<s.z {1}else{2};
    if min==max {min=(max+1)%3;}
    let med=3-max-min;
    let mut scaling=s/10216.0;
    if (med+1)%3!=max {scaling=-scaling;}
    let mut inv=scaling;
    for axis in 0..3 {let s=inv.get(axis);if s!=0.0 {inv.set(axis,1.0/s);}}
    let center=bounds.position;
    let points=input.iter().enumerate().map(|(i,&point)|{
        let p=point-center;
        QuantizedPoint{x:(p.get(med)*inv.get(med)) as i32,y:(p.get(max)*inv.get(max)) as i32,z:(p.get(min)*inv.get(min)) as i32,index:i as i32}
    }).collect();
    Some(QuantizedHull{center,scaling,axes:[min as i32,med as i32,max as i32],points})
}

#[repr(C)]
#[derive(Clone,Copy,Debug)]
pub struct HalfEdge {pub next:i32,pub reverse:i32,pub target_vertex:i32}

fn relative(edges:&[HalfEdge], id:usize, rel:i32)->Option<usize>{
    let next=(id as i64).checked_add(rel as i64)?;
    if next<0 || next as usize>=edges.len(){None}else{Some(next as usize)}
}

/// Convert the exact hull half-edge graph to Godot's public mesh, retaining
/// face/edge ordering and the clockwise index convention. Reject malformed
/// indices or cycles instead of reading beyond an allocation.
pub fn mesh_from_half_edges(vertices:&[Vector3],edges:&[HalfEdge],face_starts:&[i32])->Option<MeshData>{
    if vertices.len()>i32::MAX as usize || edges.len()>i32::MAX as usize || face_starts.len()>i32::MAX as usize{return None;}
    let mut mesh=MeshData{vertices:vertices.to_vec(),..MeshData::default()};
    let mut edge_faces=vec![-1_i32;edges.len()];
    for (face,&start) in face_starts.iter().enumerate(){
        let start=usize::try_from(start).ok()?;
        if start>=edges.len(){return None;}
        let mut indices=Vec::new();
        let mut e=start;
        loop{
            if edge_faces[e]!=-1{return None;}
            edge_faces[e]=face as i32;
            let target=edges[e].target_vertex;
            if target<0 || target as usize>=vertices.len(){return None;}
            indices.push(target);
            let reverse=relative(edges,e,edges[e].reverse)?;
            if relative(edges,reverse,edges[reverse].reverse)?!=e{return None;}
            e=relative(edges,reverse,edges[reverse].next)?;
            if e==start{break;}
        }
        if indices.len()>2{indices[1..].reverse();}
        let plane=if indices.len()>=3{Plane::from_points(vertices[indices[0] as usize],vertices[indices[1] as usize],vertices[indices[2] as usize],ClockDirection::Clockwise)}else{Plane::default()};
        mesh.faces.push(MeshFace{plane,indices});
    }
    for (i,e) in edges.iter().enumerate(){
        let reverse=relative(edges,i,e.reverse)?;
        let a=edges[reverse].target_vertex;let b=e.target_vertex;
        if a<0 || b<0 || a as usize>=vertices.len() || b as usize>=vertices.len() || edge_faces[i]<0 || edge_faces[reverse]<0{return None;}
        if a<b{mesh.edges.push(MeshEdge{vertex_a:a,vertex_b:b,face_a:edge_faces[i],face_b:edge_faces[reverse]});}
    }
    if mesh.edges.len()*2!=edges.len(){return None;}
    Some(mesh)
}

#[cfg(test)]
mod migration_tests {
    use super::*;
    #[test]
    fn quantization_matches_axis_ties(){
        let q=quantize_points(&[Vector3::ZERO,Vector3::new(1.0,1.0,1.0)]).unwrap();
        assert_eq!(q.axes,[2,1,0]);
        assert_eq!(q.center,Vector3::ZERO);
        assert_eq!(q.points[0],QuantizedPoint{x:0,y:0,z:0,index:0});
        assert!(q.points[1].x<0&&q.points[1].y<0&&q.points[1].z<0);
    }
    #[test]
    fn single_vertex_and_two_half_edges(){
        let p=[Vector3::ZERO,Vector3::new(1.0,0.0,0.0)];
        assert_eq!(mesh_from_half_edges(&p[..1],&[],&[]).unwrap().vertices.len(),1);
        let edges=[HalfEdge{next:0,reverse:1,target_vertex:1},HalfEdge{next:0,reverse:-1,target_vertex:0}];
        let m=mesh_from_half_edges(&p,&edges,&[0]).unwrap();
        assert_eq!(m.faces[0].indices,vec![1,0]);
        assert_eq!(m.edges,vec![MeshEdge{vertex_a:0,vertex_b:1,face_a:0,face_b:0}]);
        assert!(mesh_from_half_edges(&p,&edges,&[2]).is_none());
    }
}
