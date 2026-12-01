//**************************************************************************
//  face3.rs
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

//! C ABI adapter for the face3 module.

use super::*;

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_face3_get_area(self_: *const Face3) -> Real {
    (*self_).get_area()
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_face3_is_degenerate(self_: *const Face3) -> bool {
    (*self_).is_degenerate()
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_face3_get_closest_point_to(self_: *const Face3, p_point: *const Vector3, out: *mut Vector3) {
    let vertex=(*self_).vertex; let edge0=vertex[1]-vertex[0]; let edge1=vertex[2]-vertex[0]; let v0=vertex[0]-*p_point;
    let a=edge0.dot(edge0); let b=edge0.dot(edge1); let c=edge1.dot(edge1); let d=edge0.dot(v0); let e=edge1.dot(v0);
    let det=a*c-b*b; let mut s=b*e-c*d; let mut t=b*d-a*e;
    if s+t<det {
        if s<0.0 { if t<0.0 && d<0.0 { s=(-d/a).clamp(0.0,1.0); t=0.0; } else { s=0.0; t=(-e/c).clamp(0.0,1.0); } }
        else if t<0.0 { s=(-d/a).clamp(0.0,1.0); t=0.0; }
        else { let inv=1.0/det; s*=inv; t*=inv; }
    } else if s<0.0 {
        let tmp0=b+d; let tmp1=c+e;
        if tmp1>tmp0 { s=((tmp1-tmp0)/(a-2.0*b+c)).clamp(0.0,1.0); t=1.0-s; }
        else { t=(-e/c).clamp(0.0,1.0); s=0.0; }
    } else if t<0.0 {
        if a+d>b+e { s=((c+e-b-d)/(a-2.0*b+c)).clamp(0.0,1.0); t=1.0-s; }
        else { s=(-d/a).clamp(0.0,1.0); t=0.0; }
    } else { s=((c+e-b-d)/(a-2.0*b+c)).clamp(0.0,1.0); t=1.0-s; }
    out.write(vertex[0]+edge0*s+edge1*t);
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_face3_intersects_aabb(self_: *const Face3, p_aabb: *const Aabb) -> bool {
    let v=(*self_).vertex; let aabb=&*p_aabb;
    let plane=Plane::from_points(v[0],v[1],v[2],ClockDirection::Clockwise);
    if !aabb.intersects_plane(&plane) { return false; }
    for i in 0..3 { let lo=aabb.position.get(i); let hi=lo+aabb.size.get(i); let mut mn=v[0].get(i); let mut mx=mn;
        for p in &v[1..] { let x=p.get(i); if x>mx {mx=x;} if x<mn {mn=x;} } if mx<lo || hi<mn {return false;}
    }
    let edges=[v[0]-v[1],v[1]-v[2],v[2]-v[0]];
    for i in 0..12 { if let Some((from,to))=aabb.get_edge(i) { for e in edges {
        let mut axis=(from-to).cross(e); if axis.length_squared()<0.0001_f32 as Real {continue;} axis.normalize();
        let (min_a,max_a)=aabb.project_range_in_plane(&Plane::from_normal_d(axis,0.0));
        let mut min_b=axis.dot(v[0]); let mut max_b=min_b;
        for p in &v[1..] { let d=axis.dot(*p); if d<min_b {min_b=d;} if d>max_b {max_b=d;} }
        if max_a<min_b || max_b<min_a {return false;}
    } } } true
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_face3_split_by_plane(self_: *const Face3, p_plane: *const Plane, p_res: *mut Face3, p_is_point_over: *mut bool) -> i32 {
    let face=*self_; let v=face.vertex; let plane=&*p_plane;
    if (v[0]-v[1]).cross(v[0]-v[2]).length_squared()<1e-10 as Real {return 0;}
    let mut above=Vec::with_capacity(4); let mut below=Vec::with_capacity(4);
    for i in 0..3 {
        if plane.has_point(v[i],CMP_EPSILON) {above.push(v[i]);below.push(v[i]);}
        else {if plane.is_point_over(v[i]) {above.push(v[i]);} else {below.push(v[i]);}
            let mut hit=Vector3::default(); if plane.intersects_segment(v[i],v[(i+1)%3],Some(&mut hit)) {above.push(hit);below.push(hit);}
        }
        if above.len()>4 || below.len()>4 {return 0;}
    }
    if above.len()>=4 && below.len()>=4 {return 0;}
    let mut count=0;
    for (points,over) in [(&above,true),(&below,false)] {if points.len()>=3 {
        p_res.add(count).write(Face3{vertex:[points[0],points[1],points[2]]});p_is_point_over.add(count).write(over);count+=1;
        if points.len()==4 {p_res.add(count).write(Face3{vertex:[points[2],points[3],points[0]]});p_is_point_over.add(count).write(over);count+=1;}
    }} count as i32
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_face3_get_plane(face:*const Face3,direction:i32,out:*mut Plane) {
    let dir=if direction==0 {ClockDirection::Clockwise}else{ClockDirection::CounterClockwise};out.write((*face).get_plane(dir));
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_face3_random_point(face:*const Face3,a:Real,b:Real,out:*mut Vector3) {out.write((*face).random_point(a,b));}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_face3_intersects_aabb2(face:*const Face3,aabb:*const Aabb)->bool {
    let v=(*face).vertex;let aabb=&*aabb;
    let perp=(v[0]-v[2]).cross(v[0]-v[1]);let half=aabb.size*0.5;let ofs=aabb.position+half;
    let support=|axis:Vector3| Vector3::new(if axis.x>0.0{-half.x}else{half.x},if axis.y>0.0{-half.y}else{half.y},if axis.z>0.0{-half.z}else{half.z});
    let sup=support(perp);let d=perp.dot(v[0]);let da=perp.dot(ofs+sup)-d;let db=perp.dot(ofs-sup)-d;
    if da*db>0.0{return false;}
    for i in 0..3{let lo=aabb.position.get(i);let hi=lo+aabb.size.get(i);let mut mn=v[0].get(i);let mut mx=mn;
        for p in &v[1..]{let x=p.get(i);if x>mx{mx=x;}if x<mn{mn=x;}}
        if mx<lo || hi<mn{return false;}
    }
    let edges=[v[0]-v[1],v[1]-v[2],v[2]-v[0]];
    for i in 0..12 {if let Some((from,to))=aabb.get_edge(i){for e in edges{
        let axis=(from-to).cross(e);if axis.length_squared()<0.0001_f32 as Real{continue;}
        let sup=support(axis);let mut max_b=axis.dot(ofs+sup);let mut min_b=axis.dot(ofs-sup);
        if min_b>max_b{std::mem::swap(&mut min_b,&mut max_b);}
        let mut min_t=1e20;let mut max_t=-1e20;
        for p in v {let d=axis.dot(p);if d>max_t{max_t=d;}if d<min_t{min_t=d;}}
        if max_b<min_t || max_t<min_b{return false;}
    }}}true
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_face3_project_range(face:*const Face3,normal:*const Vector3,min:*mut Real,max:*mut Real) {
    let v=(*face).vertex;let n=*normal;let mut lo=n.dot(v[0]);let mut hi=lo;
    for p in &v[1..]{let d=n.dot(*p);if d>hi{hi=d;}if d<lo{lo=d;}}
    min.write(lo);max.write(hi);
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_face3_get_support(face:*const Face3,normal:*const Vector3,indices:*mut i32,max_count:i32)->i32 {
    if max_count<=0{return 0;}let f=*face;let v=f.vertex;let n=*normal;
    if (f.get_plane(ClockDirection::Clockwise).normal.dot(n) as f64)>0.98_f64 {
        let count=max_count.min(3);for i in 0..count{indices.add(i as usize).write(i);}return count;
    }
    let mut idx=0;let mut support=n.dot(v[0]);for i in 1..3{let d=n.dot(v[i]);if d>support{support=d;idx=i;}}
    for i in 0..3 {if i!=idx && i+1!=idx{continue;} // Intentional: matches original condition (no modulo here).
        let dot=(v[i]-v[(i+1)%3]).normalized().dot(n).abs();
        if (dot as f64)<0.05_f64 {let count=max_count.min(2);for j in 0..count{indices.add(j as usize).write(((j as usize+i)%3) as i32);}return count;}
    }
    indices.write(idx as i32);1
}
