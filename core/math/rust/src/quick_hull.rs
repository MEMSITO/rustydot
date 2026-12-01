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

use crate::aabb::Real;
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
#[no_mangle]
pub unsafe extern "C" fn godot_quick_hull_expand(points:*const Vector3,count:usize,center:*const Vector3,planes:*const Plane,indices:*const u32,outside_offsets:*const u32,outside:*const i32,outside_count:usize,tolerance:Real,stop:u32,context:*mut c_void,make_plane:MakePlane,emit:EmitFace)->bool{
    if count==0 || count>i32::MAX as usize || points.is_null() || center.is_null() || planes.is_null() || indices.is_null() || outside_offsets.is_null() || outside_count>count {return false;}
    let pts=core::slice::from_raw_parts(points,count);
    let indices=core::slice::from_raw_parts(indices,12);if indices.iter().any(|&i|i as usize>=count){return false;}
    let planes=core::slice::from_raw_parts(planes,4);
    let offsets=core::slice::from_raw_parts(outside_offsets,5);
    if offsets[0]!=0 || offsets[4] as usize!=outside_count || offsets.windows(2).any(|p|p[0]>p[1]){return false;}
    let outside=if outside_count==0 {&[][..]} else {if outside.is_null(){return false;}core::slice::from_raw_parts(outside,outside_count)};
    if outside.iter().any(|&i|i<0 || i as usize>=count){return false;}
    let initial=(0..4).map(|i|{
        let mut f=HullFace::new(planes[i],[indices[3*i],indices[3*i+1],indices[3*i+2]]);
        f.outside=outside[offsets[i] as usize..offsets[i+1] as usize].iter().map(|&j|j as usize).collect();f
    }).collect();
    let Some(faces)=expand_sorted(pts,*center,initial,tolerance,stop,|a,b,c|{let mut p=Plane::default();make_plane(&a,&b,&c,&mut p);p}) else{return false;};
    for f in faces{emit(context,&f.plane,f.vertices[0],f.vertices[1],f.vertices[2]);}true
}
#[cfg(test)] mod tests {use super::*;use crate::plane::ClockDirection;
#[test] fn tetrahedron(){let p=[Vector3::ZERO,Vector3::new(1.0,0.0,0.0),Vector3::new(0.0,1.0,0.0),Vector3::new(0.0,0.0,1.0)];let center=Vector3::new(0.25,0.25,0.25);let mk=|a,b,c|Plane::from_points(a,b,c,ClockDirection::Clockwise);let faces=[[0,1,2],[0,1,3],[0,2,3],[1,2,3]].into_iter().map(|mut ids|{let mut pl=mk(p[ids[0] as usize],p[ids[1] as usize],p[ids[2] as usize]);if pl.distance_to(center)>0.0{ids.swap(0,1);pl=Plane{normal:-pl.normal,d:-pl.d};}HullFace::new(pl,ids)}).collect();assert_eq!(expand(&p,&[true;4],[0,1,2,3],center,faces,0.001,100,mk).unwrap().len(),4);}
}
