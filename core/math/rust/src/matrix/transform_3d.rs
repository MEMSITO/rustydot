//**************************************************************************
//  transform_3d.rs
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

//
// transform_3d.cpp
//
// This file is part of:
// RUSTYDOT ENGINE
// https://godotengine.org
//
// Copyright (c) 2026-present Rustydot Engine contributors
// (see RUSTYDOT_AUTHORS.md)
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
//

use crate::{aabb::Aabb,math_defs::Real,basis::Basis,vector3::Vector3,plane::Plane};
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Transform3D { pub basis: Basis, pub origin: Vector3 }
const _: () = assert!(std::mem::size_of::<Transform3D>() == 12 * std::mem::size_of::<Real>());
const _: () = assert!(std::mem::align_of::<Transform3D>() == std::mem::align_of::<Real>());
const _: () = assert!(std::mem::offset_of!(Transform3D, origin) == 9 * std::mem::size_of::<Real>());
fn comp(a:Vector3,b:Vector3)->Vector3 {Vector3::new(a.x*b.x,a.y*b.y,a.z*b.z)}
fn lerp(a:Vector3,b:Vector3,t:Real)->Vector3 {a+(b-a)*t}
impl Transform3D {
    pub fn new(basis:Basis,origin:Vector3)->Self {Self{basis,origin}}
    pub fn xform(self,v:Vector3)->Vector3 {self.basis.xform(v)+self.origin}
    pub fn xform_inv(self,v:Vector3)->Vector3 {self.basis.transposed().xform(v-self.origin)}
    pub fn inverse(self)->Self {let b=self.basis.transposed();Self::new(b,b.xform(-self.origin))}
    pub fn affine_inverse(self)->Self {let b=self.basis.inverse();Self::new(b,b.xform(-self.origin))}
    pub fn rotated(self,a:Vector3,angle:Real)->Self {let b=Basis::from_axis_angle(a,angle);Self::new(b.mul(self.basis),b.xform(self.origin))}
    pub fn rotated_local(self,a:Vector3,angle:Real)->Self {Self::new(self.basis.mul(Basis::from_axis_angle(a,angle)),self.origin)}
    pub fn rotated_basis(self,a:Vector3,angle:Real)->Self {Self::new(Basis::from_axis_angle(a,angle).mul(self.basis),self.origin)}
    pub fn scaled(self,s:Vector3)->Self {Self::new(self.basis.scaled(s),comp(self.origin,s))}
    pub fn scaled_local(self,s:Vector3)->Self {Self::new(self.basis.scaled_local(s),self.origin)}
    pub fn scaled_basis(self,s:Vector3)->Self {Self::new(self.basis.scaled(s),self.origin)}
    pub fn translated(self,p:Vector3)->Self {Self::new(self.basis,self.origin+p)}
    pub fn translated_local(self,p:Vector3)->Self {Self::new(self.basis,self.origin+self.basis.xform(p))}
    pub fn orthonormalized(self)->Self {Self::new(self.basis.orthonormalized(),self.origin)}
    pub fn orthogonalized(self)->Self {Self::new(self.basis.orthogonalized(),self.origin)}
    pub fn is_equal_approx(self,b:Self)->bool {self.basis.is_equal_approx(b.basis)&&self.origin.is_equal_approx(b.origin)}
    pub fn is_same(self,b:Self)->bool {self.basis.is_same(b.basis)&&self.origin.is_same(b.origin)}
    pub fn is_finite(self)->bool {self.basis.is_finite()&&self.origin.is_finite()}
    pub fn mul(self,b:Self)->Self {Self::new(self.basis.mul(b.basis),self.xform(b.origin))}
    pub fn inverse_xform(self,b:Self)->Self {Self::new(self.basis.transposed().mul(b.basis),self.basis.xform(b.origin-self.origin))}
    pub fn interpolate_with(self,b:Self,t:Real)->Self {
        let scale=lerp(self.basis.get_scale(),b.basis.get_scale(),t);
        let q=self.basis.get_rotation_quaternion().slerp(b.basis.get_rotation_quaternion(),t).normalized();
        Self::new(Basis::from_quaternion(q).scaled_local(scale),lerp(self.origin,b.origin,t))
    }
    pub fn xform_aabb(self,a:Aabb)->Aabb {
        let min=a.position;let max=min+a.size;
        let mut lo=self.origin;let mut hi=self.origin;
        for i in 0..3 {for j in 0..3 {
            let e=self.basis.rows[i].get(j)*min.get(j);let f=self.basis.rows[i].get(j)*max.get(j);
            let (l,h)=if e<f {(e,f)}else{(f,e)};
            lo.set(i,lo.get(i)+l);hi.set(i,hi.get(i)+h);
        }}
        Aabb::new(lo,hi-lo)
    }
    pub fn xform_inv_aabb(self,a:Aabb)->Aabb {
        let min=a.position;let max=min+a.size;
        let mut out=Aabb::new(self.xform_inv(max),Vector3::default());
        for i in 1..8 {let p=Vector3::new(if i&4==0{max.x}else{min.x},if i&2==0{max.y}else{min.y},if i&1==0{max.z}else{min.z});out.expand_to(self.xform_inv(p));}
        out
    }
    pub fn xform_plane_fast(self,p:Plane,b:Basis)->Plane {
        let point=self.xform(p.normal*p.d);let normal=b.xform(p.normal).normalized();Plane{normal,d:normal.dot(point)}
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn affine_roundtrip() {
        let a=Transform3D::new(Basis::from_scale(Vector3::new(2.0,3.0,4.0)),Vector3::new(1.0,2.0,3.0));
        let v=Vector3::new(3.0,-4.0,5.0);
        assert!(a.affine_inverse().xform(a.xform(v)).is_equal_approx(v));
        assert!(a.mul(a.affine_inverse()).is_equal_approx(Transform3D::default()));
    }
    #[test] fn local_global_translation() {
        let a=Transform3D::new(Basis::from_scale(Vector3::new(2.0,3.0,4.0)),Vector3::new(1.0,2.0,3.0));
        let v=Vector3::new(1.0,1.0,1.0);
        assert_eq!(a.translated_local(v).origin,Vector3::new(3.0,5.0,7.0));
        assert_eq!(a.translated(v).origin,Vector3::new(2.0,3.0,4.0));
    }
    #[test] fn box_scale() {
        let a=Transform3D::new(Basis::from_scale(Vector3::new(-2.0,3.0,4.0)),Vector3::new(1.0,2.0,3.0));
        let b=a.xform_aabb(Aabb::new(Vector3::default(),Vector3::new(1.0,1.0,1.0)));
        assert_eq!(b.position,Vector3::new(-1.0,2.0,3.0));assert_eq!(b.size,Vector3::new(2.0,3.0,4.0));
    }
}

#[path = "../ffi/transform_3d.rs"]
pub mod ffi;
pub use self::ffi::*;
