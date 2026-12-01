//**************************************************************************
//  geometry_3d.rs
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

use crate::math_defs::{Real, CMP_EPSILON};
use crate::vector3::Vector3;
use crate::plane::Plane;


pub fn triangle_intersection(from: Vector3, dir: Vector3, v0: Vector3, v1: Vector3, v2: Vector3, segment: bool) -> Option<Vector3> {
    let e1=v1-v0; let e2=v2-v0; let h=dir.cross(e2); let a=e1.dot(h);
    if a.abs()<CMP_EPSILON { return None; }
    let f=1.0/a; let s=from-v0; let u=f*s.dot(h);
    if u<0.0 || u>1.0 { return None; }
    let q=s.cross(e1); let v=f*dir.dot(q);
    if v<0.0 || u+v>1.0 { return None; }
    let t=f*e2.dot(q);
    let threshold = if segment { CMP_EPSILON } else { 0.00001_f32 as Real };
    if t > threshold {
        if !segment || t<=1.0 { return Some(from+dir*t); }
    } None
}


const BIG_VAL:f32=1e20;
fn edt(f:&mut [f32],start:usize,stride:usize,n:usize) {
    let mut d=vec![0.0_f32;n];let mut v=vec![0_usize;n];let mut z=vec![0.0_f32;n+1];
    let mut k=0;z[0]=-BIG_VAL;z[1]=BIG_VAL;
    let sq=|a:usize| (a as f32)*(a as f32);
    for q in 1..n {
        let intersection=|j:usize| ((f[start+q*stride]+sq(q))-(f[start+j*stride]+sq(j)))/(2.0*q as f32-2.0*j as f32);
        let mut s=intersection(v[k]);while k>0 && s<=z[k] {k-=1;s=intersection(v[k]);}
        k+=1;v[k]=q;z[k]=s;z[k+1]=BIG_VAL;
    }
    k=0;for q in 0..n {while z[k+1]<q as f32 {k+=1;}let dx=q as f32-v[k] as f32;d[q]=dx*dx+f[start+v[k]*stride];}
    for i in 0..n {f[start+i*stride]=d[i];}
}


pub fn clip_polygon(points:&[Vector3],plane:&Plane,epsilon:Real)->Vec<Vector3> {
    if points.is_empty(){return Vec::new();}
    let mut inside=0;let mut outside=0;
    let locations:Vec<i8>=points.iter().map(|&p|{let dist=plane.distance_to(p);if dist< -epsilon{inside+=1;1}else if dist>epsilon{outside+=1;-1}else{0}}).collect();
    if outside==0{return points.to_vec();}if inside==0{return Vec::new();}
    let intersect=|v1:Vector3,v2:Vector3|{let segment=v1-v2;let den=plane.normal.dot(segment);let dist=-(plane.distance_to(v1)/den);v1+segment*dist};
    let mut previous=points.len()-1;let mut clipped=Vec::new();
    for i in 0..points.len(){let loc=locations[i];if loc==-1 {if locations[previous]==1{clipped.push(intersect(points[previous],points[i]));}}
        else {if loc==1 && locations[previous]==-1{clipped.push(intersect(points[i],points[previous]));}clipped.push(points[i]);}previous=i;
    }clipped
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ray_and_segment_triangle() {
        let a=Vector3::new(0.0,0.0,0.0);let b=Vector3::new(2.0,0.0,0.0);let c=Vector3::new(0.0,2.0,0.0);
        let from=Vector3::new(0.5,0.5,2.0);let dir=Vector3::new(0.0,0.0,-1.0);
        assert_eq!(triangle_intersection(from,dir,a,b,c,false),Some(Vector3::new(0.5,0.5,0.0)));
        assert_eq!(triangle_intersection(from,dir,a,b,c,true),None);
        assert_eq!(triangle_intersection(from,-dir,a,b,c,false),None);
    }
    #[test]
    fn edf_and_sdf() {
        let voxels=[false,true,false];let mut d=[0_u32;3];
        unsafe {godot_geometry_3d_generate_edf(voxels.as_ptr(),3,3,1,1,false,d.as_mut_ptr());}
        assert_eq!(d,[1,0,1]);let mut sdf=[0_i8;3];let other=[0_u32,1,0];
        unsafe {godot_geometry_3d_generate_sdf8(d.as_ptr(),other.as_ptr(),3,sdf.as_mut_ptr());}
        assert_eq!(sdf,[1,-1,1]);
    }
    #[test]
    fn clip_polygon_halfspace() {
        let p=[Vector3::new(-1.0,0.0,0.0),Vector3::new(1.0,0.0,0.0),Vector3::new(-1.0,2.0,0.0)];
        let plane=Plane::from_normal_d(Vector3::new(1.0,0.0,0.0),0.0);
        let clipped=clip_polygon(&p,&plane,CMP_EPSILON);
        assert_eq!(clipped.len(),4);assert!(clipped.iter().all(|v| v.x<=CMP_EPSILON));
    }
}

pub fn get_closest_point_to_segment(point: Vector3, a: Vector3, b: Vector3) -> Vector3 {

    let p = point - a; let n = b - a; let l2 = n.length_squared();
    if l2 < 1e-20_f32 as Real { a } else {
        let d = n.dot(p) / l2;
        if d <= 0.0 { a } else if d >= 1.0 { b } else { a + n * d }
    }
}


pub fn get_closest_point_to_segment_uncapped(point: Vector3, a: Vector3, b: Vector3) -> Vector3 {

    let p = point - a; let n = b - a; let l2 = n.length_squared();
    if l2 < 1e-20_f32 as Real { a } else {
        let d = n.dot(p) / l2;
        a + n * d
    }
}


#[path = "../ffi/geometry_3d.rs"]
pub mod ffi;
pub use self::ffi::*;
