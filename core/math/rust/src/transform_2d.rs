//**************************************************************************
//  transform_2d.rs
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

use crate::aabb::{Real,is_equal_approx_real};
use crate::vector2::Vector2;
use crate::rect2::Rect2;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform2D { pub columns: [Vector2;3] }
const _: () = assert!(std::mem::size_of::<Transform2D>() == 6 * std::mem::size_of::<Real>());
const _: () = assert!(std::mem::align_of::<Transform2D>() == std::mem::align_of::<Real>());
const _: () = assert!(std::mem::offset_of!(Transform2D, columns) == 0);
impl Default for Transform2D {
    fn default() -> Self { Self::IDENTITY }
}
const PI: Real = std::f64::consts::PI as Real;
const TAU: Real = std::f64::consts::TAU as Real;
#[inline] fn sign(v:Real)->Real { if v<0.0 {-1.0} else if v>0.0 {1.0} else {0.0} }
#[inline] fn mul(a:Vector2,b:Vector2)->Vector2 { Vector2::new(a.x*b.x,a.y*b.y) }
#[inline] fn lerp(a:Real,b:Real,w:Real)->Real { a+(b-a)*w }
#[inline] fn lerp_v(a:Vector2,b:Vector2,w:Real)->Vector2 { Vector2::new(lerp(a.x,b.x,w),lerp(a.y,b.y,w)) }
#[inline] fn lerp_angle(a:Real,b:Real,w:Real)->Real { let d=(b-a)%TAU; a+((2.0*d)%TAU-d)*w }
impl Transform2D {
    pub const IDENTITY: Self=Self::new(Vector2::new(1.0,0.0),Vector2::new(0.0,1.0),Vector2::new(0.0,0.0));
    pub const fn new(x:Vector2,y:Vector2,origin:Vector2)->Self { Self{columns:[x,y,origin]} }
    pub fn from_rotation(rot:Real,pos:Vector2)->Self {
        let cr=rot.cos(); let sr=rot.sin(); Self::new(Vector2::new(cr,sr),Vector2::new(-sr,cr),pos)
    }
    pub fn from_components(rot:Real,scale:Vector2,skew:Real,pos:Vector2)->Self {
        Self::new(Vector2::new(rot.cos()*scale.x,rot.sin()*scale.x),Vector2::new(-(rot+skew).sin()*scale.y,(rot+skew).cos()*scale.y),pos)
    }
    pub fn basis_xform(self,v:Vector2)->Vector2 {
        Vector2::new(self.columns[0].x*v.x+self.columns[1].x*v.y,self.columns[0].y*v.x+self.columns[1].y*v.y)
    }
    pub fn basis_xform_inv(self,v:Vector2)->Vector2 { Vector2::new(self.columns[0].dot(v),self.columns[1].dot(v)) }
    pub fn xform(self,v:Vector2)->Vector2 { self.basis_xform(v)+self.columns[2] }
    pub fn xform_inv(self,v:Vector2)->Vector2 { self.basis_xform_inv(v-self.columns[2]) }
    pub fn xform_rect(self,r:Rect2)->Rect2 {
        let x=self.columns[0]*r.size.x; let y=self.columns[1]*r.size.y; let pos=self.xform(r.position);
        Rect2::new(pos,Vector2::default()).expanded(pos+x).expanded(pos+y).expanded(pos+x+y)
    }
    pub fn xform_rect_inv(self,r:Rect2)->Rect2 {
        let p=r.position; let e=r.end();
        let ends=[self.xform_inv(p),self.xform_inv(Vector2::new(p.x,e.y)),self.xform_inv(e),self.xform_inv(Vector2::new(e.x,p.y))];
        Rect2::new(ends[0],Vector2::default()).expanded(ends[1]).expanded(ends[2]).expanded(ends[3])
    }
    #[inline] pub fn get_origin(&self)->Vector2 {self.columns[2]}
    #[inline] pub fn set_origin(&mut self, origin:Vector2) {self.columns[2]=origin;}
    #[inline] pub fn invert(&mut self) {*self=self.inverse();}
    #[inline] pub fn affine_invert(&mut self) {*self=self.affine_inverse();}
    #[inline] pub fn orthonormalize(&mut self) {*self=self.orthonormalized();}
    #[inline] pub fn set_rotation(&mut self, rotation:Real) {*self=self.with_rotation(rotation);}
    #[inline] pub fn set_skew(&mut self, skew:Real) {*self=self.with_skew(skew);}
    #[inline] pub fn set_scale(&mut self, scale:Vector2) {*self=self.with_scale(scale);}
    #[inline] pub fn set_rotation_and_scale(&mut self, rotation:Real, scale:Vector2) {
        *self=Self::from_rotation(rotation,self.columns[2]).scaled_local(scale);
    }
    #[inline] pub fn set_rotation_scale_and_skew(&mut self, rotation:Real, scale:Vector2, skew:Real) {
        *self=Self::from_components(rotation,scale,skew,self.columns[2]);
    }
    #[inline] pub fn rotate(&mut self, angle:Real) {*self=self.rotated(angle);}
    #[inline] pub fn scale(&mut self, scale:Vector2) {*self=self.scaled(scale);}
    #[inline] pub fn scale_basis(&mut self, scale:Vector2) {*self=self.scaled_basis(scale);}
    #[inline] pub fn translate_local(&mut self, offset:Vector2) {*self=self.translated_local(offset);}
    pub fn determinant(self)->Real {self.columns[0].x*self.columns[1].y-self.columns[0].y*self.columns[1].x}
    pub fn inverse(mut self)->Self {
        let tmp=self.columns[0].y; self.columns[0].y=self.columns[1].x; self.columns[1].x=tmp;
        self.columns[2]=self.basis_xform(-self.columns[2]); self
    }
    // MATH_CHECKS is enforced by the C++ wrapper. Like unchecked C++, a singular
    // basis here can produce infinities/NaNs rather than silently changing the matrix.
    pub fn affine_inverse(mut self)->Self {
        let idet=1.0/self.determinant(); let tmp=self.columns[0].x; self.columns[0].x=self.columns[1].y; self.columns[1].y=tmp;
        self.columns[0]=mul(self.columns[0],Vector2::new(idet,-idet)); self.columns[1]=mul(self.columns[1],Vector2::new(-idet,idet));
        self.columns[2]=self.basis_xform(-self.columns[2]); self
    }
    pub fn get_rotation(self)->Real { self.columns[0].y.atan2(self.columns[0].x) }
    pub fn get_skew(self)->Real {
        let d=self.columns[0].normalized().dot(self.columns[1].normalized()*sign(self.determinant()));
        let a=if d< -1.0 {PI} else if d>1.0 {0.0} else {d.acos()}; a-PI*0.5
    }
    pub fn with_skew(mut self,angle:Real)->Self {
        let det=self.determinant(); self.columns[1]=(self.columns[0].rotated(PI*0.5+angle).normalized()*sign(det))*self.columns[1].length(); self
    }
    pub fn get_scale(self)->Vector2 {Vector2::new(self.columns[0].length(),sign(self.determinant())*self.columns[1].length())}
    pub fn with_scale(mut self,scale:Vector2)->Self {
        self.columns[0]=self.columns[0].normalized()*scale.x; self.columns[1]=self.columns[1].normalized()*scale.y; self
    }
    pub fn with_rotation(self,rot:Real)->Self { Self::from_rotation(rot,self.columns[2]).with_scale(self.get_scale()) }
    pub fn scaled_basis(mut self,scale:Vector2)->Self { self.columns[0]=mul(self.columns[0],scale); self.columns[1]=mul(self.columns[1],scale); self }
    pub fn scaled(self,scale:Vector2)->Self { let mut out=self.scaled_basis(scale); out.columns[2]=mul(out.columns[2],scale); out }
    pub fn scaled_local(self,scale:Vector2)->Self {Self::new(self.columns[0]*scale.x,self.columns[1]*scale.y,self.columns[2])}
    pub fn translated(mut self,offset:Vector2)->Self {self.columns[2]=self.columns[2]+offset; self}
    pub fn translated_local(self,offset:Vector2)->Self {self.translated(self.basis_xform(offset))}
    pub fn untranslated(mut self)->Self { self.columns[2]=Vector2::default(); self }
    pub fn multiplied(self,other:Self)->Self {Self::new(self.basis_xform(other.columns[0]),self.basis_xform(other.columns[1]),self.xform(other.columns[2]))}
    pub fn rotated(self,angle:Real)->Self {Self::from_rotation(angle,Vector2::default()).multiplied(self)}
    pub fn rotated_local(self,angle:Real)->Self {self.multiplied(Self::from_rotation(angle,Vector2::default()))}
    pub fn orthonormalized(mut self)->Self {
        let x=self.columns[0].normalized(); let y=(self.columns[1]-x*x.dot(self.columns[1])).normalized(); self.columns[0]=x; self.columns[1]=y; self
    }
    pub fn is_conformal(self)->bool {
        let x=self.columns[0]; let y=self.columns[1];
        (is_equal_approx_real(x.x,y.y)&&is_equal_approx_real(x.y,-y.x)) || (is_equal_approx_real(x.x,-y.y)&&is_equal_approx_real(x.y,y.x))
    }
    pub fn is_equal_approx(self,other:Self)->bool { (0..3).all(|i| self.columns[i].is_equal_approx(other.columns[i])) }
    pub fn is_same(self,other:Self)->bool { (0..3).all(|i| self.columns[i].is_same(other.columns[i])) }
    pub fn is_finite(self)->bool {self.columns.iter().all(|v| v.is_finite())}
    pub fn looking_at(self,target:Vector2)->Self {
        let out=Self::from_rotation(self.get_rotation(),self.columns[2]); let target_position=self.affine_inverse().xform(target);
        out.with_rotation(out.get_rotation()+mul(target_position,self.get_scale()).angle())
    }
    pub fn interpolate_with(self,other:Self,w:Real)->Self {
        Self::from_components(lerp_angle(self.get_rotation(),other.get_rotation(),w),lerp_v(self.get_scale(),other.get_scale(),w),lerp_angle(self.get_skew(),other.get_skew(),w),lerp_v(self.columns[2],other.columns[2],w))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn v(x:Real,y:Real)->Vector2 {Vector2::new(x,y)}
    #[test] fn affine_roundtrip() {
        let t=Transform2D::from_components(0.4,v(2.0,-3.0),0.2,v(5.0,-6.0)); let p=v(1.0,2.0);
        assert!(t.affine_inverse().xform(t.xform(p)).is_equal_approx(p));
        assert!(t.multiplied(t.affine_inverse()).is_equal_approx(Transform2D::IDENTITY));
    }
    #[test] fn composition_and_local_translation() {
        let t=Transform2D::from_rotation(0.6,v(1.0,2.0)); let q=Transform2D::from_rotation(-0.3,v(3.0,4.0)); let p=v(2.0,1.0);
        assert!(t.multiplied(q).xform(p).is_equal_approx(t.xform(q.xform(p))));
        assert!(t.translated_local(p).columns[2].is_equal_approx(t.xform(p)));
    }
    #[test] fn array_ffi_and_rect() {
        let t=Transform2D::from_rotation(0.5,v(2.0,3.0));
        let points=[v(0.0,0.0),v(2.0,-1.0)]; let mut out=[Vector2::default();2];
        unsafe { godot_transform_2d_xform_array(&t,points.as_ptr(),points.len(),out.as_mut_ptr()); }
        for i in 0..2 { assert_eq!(out[i],t.xform(points[i])); }
        unsafe { godot_transform_2d_xform_inv_array(&t,out.as_ptr(),out.len(),out.as_mut_ptr()); }
        for i in 0..2 { assert!(out[i].is_equal_approx(points[i])); }
        unsafe { godot_transform_2d_xform_array(&t,std::ptr::null(),0,std::ptr::null_mut()); }
        let rect=Rect2::new(v(1.0,2.0),v(3.0,4.0));
        assert_eq!(Transform2D::default().xform_rect(rect),rect);
    }
    #[test] fn interpolation_and_orthonormalization() {
        let a=Transform2D::default(); let b=Transform2D::from_rotation(1.0,v(4.0,2.0));
        let m=a.interpolate_with(b,0.5); assert!(m.columns[2].is_equal_approx(v(2.0,1.0))); assert!(is_equal_approx_real(m.get_rotation(),0.5));
        assert!(b.scaled_local(v(2.0,3.0)).orthonormalized().is_equal_approx(b));
    }
}

// C ABI: required pointers must be valid and aligned; optional outputs may be null.
#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_invert(this: *mut Transform2D) { let s = *this; this.write(s.inverse()); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_affine_invert(this: *mut Transform2D) { let s = *this; this.write(s.affine_inverse()); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_orthonormalize(this: *mut Transform2D) { let s = *this; this.write(s.orthonormalized()); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_inverse(this: *const Transform2D, out: *mut Transform2D) { let s = *this; out.write(s.inverse()); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_orthonormalized(this: *const Transform2D, out: *mut Transform2D) { let s = *this; out.write(s.orthonormalized()); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_get_skew(this: *const Transform2D) -> Real { let s = *this; s.get_skew() }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_get_rotation(this: *const Transform2D) -> Real { let s = *this; s.get_rotation() }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_determinant(this: *const Transform2D) -> Real { let s = *this; s.determinant() }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_is_conformal(this: *const Transform2D) -> bool { let s = *this; s.is_conformal() }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_is_finite(this: *const Transform2D) -> bool { let s = *this; s.is_finite() }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_is_equal_approx(this: *const Transform2D, other: *const Transform2D) -> bool { let s = *this; let other = *other; s.is_equal_approx(other) }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_is_same(this: *const Transform2D, other: *const Transform2D) -> bool { let s = *this; let other = *other; s.is_same(other) }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_get_scale(this: *const Transform2D, out: *mut Vector2) { let s = *this; out.write(s.get_scale()); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_set_rotation(this: *mut Transform2D, angle: Real) { let s = *this; this.write(s.with_rotation(angle)); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_set_skew(this: *mut Transform2D, angle: Real) { let s = *this; this.write(s.with_skew(angle)); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_rotate(this: *mut Transform2D, angle: Real) { let s = *this; this.write(s.rotated(angle)); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_set_scale(this: *mut Transform2D, value: *const Vector2) { let s = *this; let value = *value; this.write(s.with_scale(value)); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_scale(this: *mut Transform2D, value: *const Vector2) { let s = *this; let value = *value; this.write(s.scaled(value)); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_scale_basis(this: *mut Transform2D, value: *const Vector2) { let s = *this; let value = *value; this.write(s.scaled_basis(value)); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_translate_local(this: *mut Transform2D, value: *const Vector2) { let s = *this; let value = *value; this.write(s.translated_local(value)); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_scaled(this: *const Transform2D, value: *const Vector2, out: *mut Transform2D) { let s = *this; let value = *value; out.write(s.scaled(value)); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_scaled_local(this: *const Transform2D, value: *const Vector2, out: *mut Transform2D) { let s = *this; let value = *value; out.write(s.scaled_local(value)); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_translated(this: *const Transform2D, value: *const Vector2, out: *mut Transform2D) { let s = *this; let value = *value; out.write(s.translated(value)); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_translated_local(this: *const Transform2D, value: *const Vector2, out: *mut Transform2D) { let s = *this; let value = *value; out.write(s.translated_local(value)); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_looking_at(this: *const Transform2D, value: *const Vector2, out: *mut Transform2D) { let s = *this; let value = *value; out.write(s.looking_at(value)); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_rotated(this: *const Transform2D, angle: Real, out: *mut Transform2D) { let s = *this; out.write(s.rotated(angle)); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_rotated_local(this: *const Transform2D, angle: Real, out: *mut Transform2D) { let s = *this; out.write(s.rotated_local(angle)); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_untranslated(this: *const Transform2D, out: *mut Transform2D) { let s = *this; out.write(s.untranslated()); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_multiply(this: *const Transform2D, other: *const Transform2D, out: *mut Transform2D) { let s = *this; let other = *other; out.write(s.multiplied(other)); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_interpolate_with(this: *const Transform2D, other: *const Transform2D, weight: Real, out: *mut Transform2D) { let s = *this; let other = *other; out.write(s.interpolate_with(other, weight)); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_from_rotation(rotation: Real, position: *const Vector2, out: *mut Transform2D) { let position = *position; out.write(Transform2D::from_rotation(rotation,position)); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_from_components(rotation: Real, scale: *const Vector2, skew: Real, position: *const Vector2, out: *mut Transform2D) { let scale = *scale; let position = *position; out.write(Transform2D::from_components(rotation,scale,skew,position)); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_xform_rect(this: *const Transform2D, rect: *const Rect2, out: *mut Rect2) { let s = *this; let rect = *rect; out.write(s.xform_rect(rect)); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_xform_array(this: *const Transform2D, points: *const Vector2, count: usize, out: *mut Vector2) {
    if count == 0 {return;}
    if points.is_null() || out.is_null() || count > (isize::MAX as usize)/std::mem::size_of::<Vector2>() {return;}
    let t=*this;
    for i in 0..count { let p=points.add(i).read(); out.add(i).write(t.xform(p)); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_xform_rect_inv(this: *const Transform2D, rect: *const Rect2, out: *mut Rect2) { let s = *this; let rect = *rect; out.write(s.xform_rect_inv(rect)); }

#[no_mangle]
pub unsafe extern "C" fn godot_transform_2d_xform_inv_array(this: *const Transform2D, points: *const Vector2, count: usize, out: *mut Vector2) {
    if count == 0 {return;}
    if points.is_null() || out.is_null() || count > (isize::MAX as usize)/std::mem::size_of::<Vector2>() {return;}
    let t=*this;
    for i in 0..count { let p=points.add(i).read(); out.add(i).write(t.xform_inv(p)); }
}
