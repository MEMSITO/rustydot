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

use crate::aabb::Aabb;
use crate::math_defs::{Real, CMP_EPSILON};
use crate::plane::{Plane, ClockDirection};
use crate::vector3::Vector3;

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Face3 { pub vertex: [Vector3; 3] }
const _: () = assert!(std::mem::size_of::<Face3>() == 9 * std::mem::size_of::<Real>());


impl Face3 {
    #[inline]
    pub const fn new(a:Vector3,b:Vector3,c:Vector3)->Self {Self{vertex:[a,b,c]}}
    pub fn get_plane(self,dir:ClockDirection)->Plane {Plane::from_points(self.vertex[0],self.vertex[1],self.vertex[2],dir)}
    pub fn random_point(self,mut a:Real,mut b:Real)->Vector3 {if a>b {std::mem::swap(&mut a,&mut b);} self.vertex[0]*a+self.vertex[1]*(b-a)+self.vertex[2]*(1.0-b)}
    pub fn get_area(self)->Real {(self.vertex[0]-self.vertex[1]).cross(self.vertex[0]-self.vertex[2]).length()*0.5}
    pub fn is_degenerate(self)->bool {(self.vertex[0]-self.vertex[1]).cross(self.vertex[0]-self.vertex[2]).length_squared()<1e-10 as Real}
    pub fn intersects_ray(self,from:Vector3,dir:Vector3)->Option<Vector3> {crate::geometry_3d::triangle_intersection(from,dir,self.vertex[0],self.vertex[1],self.vertex[2],false)}
    pub fn intersects_segment(self,from:Vector3,to:Vector3)->Option<Vector3> {crate::geometry_3d::triangle_intersection(from,to-from,self.vertex[0],self.vertex[1],self.vertex[2],true)}
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn face_area_plane_and_ray() {
        let face=Face3::new(Vector3::ZERO,Vector3::new(2.0,0.0,0.0),Vector3::new(0.0,2.0,0.0));
        assert_eq!(face.get_area(),2.0);assert!(!face.is_degenerate());
        let plane=face.get_plane(ClockDirection::Clockwise);assert!(plane.has_point(face.vertex[1],CMP_EPSILON));
        assert_eq!(face.intersects_ray(Vector3::new(0.5,0.5,1.0),Vector3::new(0.0,0.0,-1.0)),Some(Vector3::new(0.5,0.5,0.0)));
        assert!(Face3::default().is_degenerate());
    }
    #[test]
    fn aabb_intersection() {
        let face=Face3::new(Vector3::ZERO,Vector3::new(2.0,0.0,0.0),Vector3::new(0.0,2.0,0.0));
        let near=Aabb::new(Vector3::new(0.1,0.1,-0.1),Vector3::new(0.2,0.2,0.2));
        let far=Aabb::new(Vector3::new(10.0,10.0,10.0),Vector3::new(1.0,1.0,1.0));
        unsafe {assert!(godot_face3_intersects_aabb(&face,&near));assert!(!godot_face3_intersects_aabb(&face,&far));assert!(godot_face3_intersects_aabb2(&face,&near));assert!(!godot_face3_intersects_aabb2(&face,&far));}
    }
}

#[path = "../ffi/face3.rs"]
pub mod ffi;
pub use self::ffi::*;
