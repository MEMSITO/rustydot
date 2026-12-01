//**************************************************************************
//  quick_hull.rs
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

// Ported computational kernels for Rustydot. FFI pointers are borrowed for the
// duration of each synchronous call; C++ retains ownership of engine objects.

use crate::math_defs::Real;
use crate::vector3::Vector3;
use crate::plane::Plane;
use std::collections::HashMap;
use core::ffi::c_void;

#[derive(Clone, Debug)]
pub struct HullFace { pub plane: Plane, pub vertices: [u32;3], outside: Vec<usize> }
impl HullFace {fn new(plane:Plane,vertices:[u32;3])->Self{Self{plane,vertices,outside:Vec::new()}}}

/// Expand the four initial faces. The ordered edge vector preserves first encounter
/// order, independent of Rust's randomized hash table iteration.
pub fn expand(points:&[Vector3],valid:&[bool],simplex:[usize;4],center:Vector3,mut faces:Vec<HullFace>,tolerance:Real,stop:u32,make_plane:impl FnMut(Vector3,Vector3,Vector3)->Plane)->Option<Vec<HullFace>>{
    if points.len()!=valid.len() || faces.len()!=4 || simplex.iter().any(|&i|i>=points.len()){return None;}
    for (i,&point) in points.iter().enumerate(){
        if !valid[i] || simplex.contains(&i){continue;}
        if let Some(face)=faces.iter_mut().find(|f| f.plane.distance_to(point)>tolerance){face.outside.push(i);}
    }
    faces.sort_by_key(|f|f.outside.len());
    expand_sorted(points,center,faces,tolerance,stop,make_plane)
}

fn expand_sorted(points:&[Vector3],center:Vector3,mut faces:Vec<HullFace>,tolerance:Real,mut stop:u32,mut make_plane:impl FnMut(Vector3,Vector3,Vector3)->Plane)->Option<Vec<HullFace>>{
    while stop>0 && faces.last().map_or(false,|f|!f.outside.is_empty()){
        stop-=1;
        let last=faces.last()?;let mut next=None;let mut best=0.0;
        for &i in &last.outside {let d=last.plane.distance_to(points[i]);if d>best{best=d;next=Some(i);}}
        let next=next?;let v=points[next];
        let mut lit=Vec::new();
        let mut edge_index=HashMap::<(u32,u32),usize>::new();
        let mut edges=Vec::<((u32,u32),u8)>::new();
        for (i,f) in faces.iter().enumerate(){
            if f.plane.distance_to(v)>0.0 {
                lit.push(i);
                for j in 0..3{let a=f.vertices[j];let b=f.vertices[(j+1)%3];let key=(a.min(b),a.max(b));let flag=if a==key.0{1}else{2};
                    let idx=*edge_index.entry(key).or_insert_with(||{let k=edges.len();edges.push((key,0));k});edges[idx].1|=flag;
                }
            }
        }
        if lit.is_empty(){return None;}
        let mut new_faces=Vec::new();
        for ((a,b),flags) in edges {if flags==3{continue;}
            let mut ids=[next as u32,a,b];
            let mut p=make_plane(points[ids[0] as usize],points[ids[1] as usize],points[ids[2] as usize]);
            if p.distance_to(center)>0.0{ids.swap(0,1);p=Plane{normal:-p.normal,d:-p.d};}
            new_faces.push(HullFace::new(p,ids));
        }
        for &i in &lit {for &j in &faces[i].outside{if j==next{continue;}if let Some(f)=new_faces.iter_mut().find(|f|f.plane.distance_to(points[j])>tolerance){f.outside.push(j);}}}
        let mut retained=Vec::with_capacity(faces.len()+new_faces.len());
        // Original moves empty newly-created faces to the front in encounter order,
        // so their final order is reversed. Nonempty new faces remain at the back.
        let mut active=Vec::new();for f in new_faces{if f.outside.is_empty(){retained.push(f);}else{active.push(f);}}retained.reverse();
        for (i,f) in faces.into_iter().enumerate(){if lit.binary_search(&i).is_err(){retained.push(f);}}
        retained.extend(active);faces=retained;
    }
    Some(faces)
}
type MakePlane=unsafe extern "C" fn(*const Vector3,*const Vector3,*const Vector3,*mut Plane);
type EmitFace=unsafe extern "C" fn(*mut c_void,*const Plane,u32,u32,u32);

#[cfg(test)] mod tests {use super::*;use crate::plane::ClockDirection;
#[test] fn tetrahedron(){let p=[Vector3::ZERO,Vector3::new(1.0,0.0,0.0),Vector3::new(0.0,1.0,0.0),Vector3::new(0.0,0.0,1.0)];let center=Vector3::new(0.25,0.25,0.25);let mk=|a,b,c|Plane::from_points(a,b,c,ClockDirection::Clockwise);let faces=[[0,1,2],[0,1,3],[0,2,3],[1,2,3]].into_iter().map(|mut ids|{let mut pl=mk(p[ids[0] as usize],p[ids[1] as usize],p[ids[2] as usize]);if pl.distance_to(center)>0.0{ids.swap(0,1);pl=Plane{normal:-pl.normal,d:-pl.d};}HullFace::new(pl,ids)}).collect();assert_eq!(expand(&p,&[true;4],[0,1,2,3],center,faces,0.001,100,mk).unwrap().len(),4);}
}

#[path = "../ffi/quick_hull.rs"]
pub mod ffi;
pub use self::ffi::*;

use crate::aabb::Aabb;
use crate::geometry_3d::{MeshData, MeshEdge, MeshFace};
use crate::plane::ClockDirection;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HullError { CannotCreate, InvalidTopology }

fn point_key(p: Vector3) -> [u64;3] {
    // Godot HashMapComparatorDefault<Vector3> uses is_same (signed zero and
    // NaN normalization), not the raw IEEE bit pattern.
    let bits = |v: Real| if v == 0.0 {0} else if v.is_nan() {Real::NAN.to_bits() as u64} else {v.to_bits() as u64};
    [bits(p.x),bits(p.y),bits(p.z)]
}
fn make_plane(a:Vector3,b:Vector3,c:Vector3)->Plane { Plane::from_points(a,b,c,ClockDirection::Clockwise) }

/// The extrema, line-distance and plane-distance searches use the exact
/// original strict tie-breaking comparisons and first-valid-point ordering.
fn initial_simplex(points: &[Vector3], valid: &[bool], axis: usize) -> [usize;4] {
    let mut simplex=[0_usize;4];
    let (mut min,mut max)=(0.0,0.0);
    for (i,&point) in points.iter().enumerate() {
        if !valid[i] { continue; }
        let d=point.get(axis);
        if i==0 || d<min {simplex[0]=i;min=d;}
        if i==0 || d>max {simplex[1]=i;max=d;}
    }
    let rel=points[simplex[0]]-points[simplex[1]];
    let mut maxd=0.0;
    for (i,&point) in points.iter().enumerate() {
        if !valid[i] {continue;}
        let n=rel.cross(points[simplex[0]]-point).cross(rel).normalized();
        let d=(n.dot(points[simplex[0]])-n.dot(point)).abs();
        if i==0 || d>maxd {simplex[2]=i;maxd=d;}
    }
    let plane=make_plane(points[simplex[0]],points[simplex[1]],points[simplex[2]]);
    maxd=0.0;
    for (i,&point) in points.iter().enumerate() {
        if !valid[i] {continue;}
        let d=plane.distance_to(point).abs();
        if i==0 || d>maxd {simplex[3]=i;maxd=d;}
    }
    simplex
}

/// Stable face IDs and first-insertion edge ordering reproduce Godot's List
/// and insertion-ordered HashMap. No randomized map iteration affects output.
#[derive(Clone, Copy, Default)]
struct Connections { left: Option<usize>, right: Option<usize> }
fn edge_key(a:i32,b:i32)->(i32,i32) {(a.min(b),a.max(b))}

fn merge_faces(points: &[Vector3], triangles: Vec<HullFace>) -> Result<MeshData,HullError> {
    let mut faces: Vec<Option<MeshFace>>=Vec::new();
    let mut ordered: Vec<Option<((i32,i32),Connections)>>=Vec::new();
    let mut lookup=HashMap::<(i32,i32),usize>::new();
    for f in triangles {
        let ids=f.vertices.map(|i|i as i32);
        let id=faces.len();
        faces.push(Some(MeshFace{plane:f.plane,indices:ids.to_vec()}));
        for j in 0..3 {
            let (a,b)=(ids[j],ids[(j+1)%3]);
            let key=edge_key(a,b);
            let e=*lookup.entry(key).or_insert_with(||{let i=ordered.len();ordered.push(Some((key,Connections::default())));i});
            let connections=&mut ordered[e].as_mut().ok_or(HullError::InvalidTopology)?.1;
            if key.0==a {connections.left=Some(id);} else {connections.right=Some(id);}
        }
    }
    for current in 0..faces.len() {
        let Some(mut f)=faces[current].take() else {continue;};
        let mut i=0;
        while i<f.indices.len() {
            let (a,b)=(f.indices[i],f.indices[(i+1)%f.indices.len()]);
            let key=edge_key(a,b);
            let e=*lookup.get(&key).ok_or(HullError::InvalidTopology)?;
            let conn=ordered[e].ok_or(HullError::InvalidTopology)?.1;
            let other=(if conn.left==Some(current) {conn.right} else {conn.left}).ok_or(HullError::InvalidTopology)?;
            if other==current {return Err(HullError::InvalidTopology);}
            let o=faces[other].as_ref().ok_or(HullError::InvalidTopology)?;
            if o.plane.is_equal_approx(&f.plane) {
                let other_face=faces[other].take().ok_or(HullError::InvalidTopology)?;
                let n=other_face.indices.len();
                let j=other_face.indices.iter().position(|&id|id==a).ok_or(HullError::InvalidTopology)?;
                for k in 0..n {
                    let idx=other_face.indices[(k+j)%n];
                    let next=other_face.indices[(k+j+1)%n];
                    if idx==b && next==a {break;}
                    if idx!=a {f.indices.insert(i+1,idx);i+=1;}
                    let e2=*lookup.get(&edge_key(idx,next)).ok_or(HullError::InvalidTopology)?;
                    let c=&mut ordered[e2].as_mut().ok_or(HullError::InvalidTopology)?.1;
                    if c.left==Some(other){c.left=Some(current);}else if c.right==Some(other){c.right=Some(current);}
                }
                for (_,c) in ordered.iter_mut().flatten() {
                    if c.left==Some(other){c.left=None;}
                    if c.right==Some(other){c.right=None;}
                }
                lookup.remove(&key);ordered[e]=None;
            }
            i+=1;
        }
        faces[current]=Some(f);
    }
    let mut mesh=MeshData{vertices:points.to_vec(),..MeshData::default()};
    let mut remap=vec![None;faces.len()];
    for (id,f) in faces.into_iter().enumerate() {
        if let Some(f)=f {remap[id]=Some(mesh.faces.len() as i32);mesh.faces.push(f);}
    }
    for ((a,b),c) in ordered.into_iter().flatten() {
        let face_a=c.left.and_then(|id|remap[id]).ok_or(HullError::InvalidTopology)?;
        let face_b=c.right.and_then(|id|remap[id]).ok_or(HullError::InvalidTopology)?;
        mesh.edges.push(MeshEdge{vertex_a:a,vertex_b:b,face_a,face_b});
    }
    Ok(mesh)
}

/// Complete finite-input QuickHull build. `unit_epsilon` comes from the C++
/// configuration, including precise math checks; debug_stop retains its meaning.
pub fn build(points:&[Vector3],unit_epsilon:Real,debug_stop:u32)->Result<MeshData,HullError> {
    if points.is_empty() || points.len()>i32::MAX as usize || points.iter().any(|p|!p.is_finite()) {return Err(HullError::CannotCreate);}
    let mut bounds=Aabb::new(points[0],Vector3::ZERO);
    for &p in &points[1..] {bounds.expand_to(p);}
    if bounds.size==Vector3::ZERO {return Err(HullError::CannotCreate);}
    let mut cache=HashSet::new();
    let valid:Vec<bool>=points.iter().map(|p|cache.insert(point_key(p.snappedf(0.0001)))).collect();
    let simplex=initial_simplex(points,&valid,bounds.get_longest_axis_index() as usize);
    let mut center=Vector3::ZERO;
    for i in simplex {center+=points[i];}
    center/=4.0;
    let mut faces=Vec::new();
    for order in [[0,1,2],[0,1,3],[0,2,3],[1,2,3]] {
        let mut ids=order.map(|i|simplex[i] as u32);
        let mut plane=make_plane(points[ids[0] as usize],points[ids[1] as usize],points[ids[2] as usize]);
        if plane.is_point_over(center) {ids.swap(0,1);plane=plane.neg();}
        faces.push(HullFace::new(plane,ids));
    }
    let tolerance=3.0*unit_epsilon*(bounds.size.x+bounds.size.y+bounds.size.z);
    let faces=expand(points,&valid,simplex,center,faces,tolerance,debug_stop,make_plane).ok_or(HullError::InvalidTopology)?;
    merge_faces(points,faces)
}

#[cfg(test)]
mod full_hull_tests {
    use super::*;
    #[test]
    fn full_tetrahedron() {
        let p=[Vector3::ZERO,Vector3::new(1.0,0.0,0.0),Vector3::new(0.0,1.0,0.0),Vector3::new(0.0,0.0,1.0)];
        let m=build(&p,0.001,u32::MAX).unwrap();
        assert_eq!((m.faces.len(),m.edges.len()),(4,6));
        assert!(m.edges.iter().all(|e|e.face_a>=0&&e.face_b>=0));
    }
    #[test]
    fn cube_coplanar_faces_and_duplicate() {
        let mut p=Vec::new();
        for x in [-1.0,1.0] {for y in [-1.0,1.0] {for z in [-1.0,1.0] {p.push(Vector3::new(x,y,z));}}}
        p.push(p[0]);
        let mesh=build(&p,0.001,u32::MAX).unwrap();
        assert_eq!((mesh.faces.len(),mesh.edges.len()),(6,12));
        assert!(mesh.faces.iter().all(|f|f.indices.len()==4));
    }
    #[test]
    fn empty_and_identical_points() {
        assert_eq!(build(&[],0.001,u32::MAX).unwrap_err(),HullError::CannotCreate);
        assert_eq!(build(&[Vector3::ZERO;4],0.001,u32::MAX).unwrap_err(),HullError::CannotCreate);
    }
}
