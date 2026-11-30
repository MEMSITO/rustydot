//**************************************************************************
//  quaternion.rs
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

// FFI contract: non-null, aligned, initialized input pointers to the declared
// C-compatible types. Output pointers must be valid for writes; rotate_sh
// requires nine initialized Real coefficients. Inputs are copied before outputs
// are written, and no pointer is retained by Rust. The C++ wrappers enforce
// engine diagnostics; the native Rust methods perform the arithmetic.

use crate::aabb::{Real, CMP_EPSILON, is_equal_approx_real};
use crate::vector3::Vector3;
use crate::math_funcs;
use crate::basis::Basis;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quaternion { pub x: Real, pub y: Real, pub z: Real, pub w: Real }
// Match the field order used by Quaternion in core/math/quaternion.h.
const _: () = assert!(std::mem::offset_of!(Quaternion, x) == 0);
const _: () = assert!(std::mem::offset_of!(Quaternion, y) == std::mem::size_of::<Real>());
const _: () = assert!(std::mem::offset_of!(Quaternion, z) == 2 * std::mem::size_of::<Real>());
const _: () = assert!(std::mem::offset_of!(Quaternion, w) == 3 * std::mem::size_of::<Real>());
impl Default for Quaternion { fn default() -> Self { Self::new(0.0,0.0,0.0,1.0) } }
const _: () = assert!(std::mem::size_of::<Quaternion>() == 4*std::mem::size_of::<Real>());
const _: () = assert!(std::mem::align_of::<Quaternion>() == std::mem::align_of::<Real>());
pub(crate) fn acos(x: Real) -> Real {
    if x < -1.0 {
        std::f64::consts::PI as Real
    } else if x > 1.0 {
        0.0
    } else {
        x.acos()
    }
}
pub(crate) fn same(a: Real,b: Real)->bool { a==b || (a.is_nan() && b.is_nan()) }
impl Quaternion {
    pub const fn new(x: Real,y: Real,z: Real,w: Real)->Self { Self{x,y,z,w} }
    pub fn dot(self,b:Self)->Real { self.x*b.x+self.y*b.y+self.z*b.z+self.w*b.w }
    pub fn length_squared(self)->Real { self.dot(self) }
    pub fn length(self)->Real { self.length_squared().sqrt() }
    pub fn scaled(self,s:Real)->Self { Self::new(self.x*s,self.y*s,self.z*s,self.w*s) }
    pub fn normalized(self)->Self { self.scaled(1.0/self.length()) }
    pub fn is_normalized(self,tol:Real)->bool { (self.length_squared()-1.0).abs()<tol }
    pub fn inverse(self)->Self { Self::new(-self.x,-self.y,-self.z,self.w) }
    pub fn is_equal_approx(self,b:Self)->bool {
        is_equal_approx_real(self.x,b.x)&&is_equal_approx_real(self.y,b.y)&&is_equal_approx_real(self.z,b.z)&&is_equal_approx_real(self.w,b.w)
    }
    pub fn is_same(self,b:Self)->bool {
        same(self.x,b.x)&&same(self.y,b.y)&&same(self.z,b.z)&&same(self.w,b.w)
    }
    pub fn is_finite(self)->bool {
        self.x.is_finite()&&self.y.is_finite()&&self.z.is_finite()&&self.w.is_finite()
    }
    pub fn angle_to(self,b:Self)->Real { let d=self.dot(b); acos(d*d*2.0-1.0) }
    pub fn get_axis(self)->Vector3 {
        let v=Vector3::new(self.x,self.y,self.z);
        if (self.w.abs() as f64)>1.0-0.00001 {
            v
        } else {
            v*(1.0/(1.0-self.w*self.w).sqrt())
        }
    }
    pub fn get_angle(self)->Real { 2.0*acos(self.w) }
    pub fn log(self)->Self {
        let v=if (self.w.abs() as f64)>1.0-0.00001 {
            Vector3::new(self.x*2.0,self.y*2.0,self.z*2.0)
        } else {
            self.get_axis()*self.get_angle()
        };
        Self::new(v.x,v.y,v.z,0.0)
    }
    // The tolerance is supplied by C++ (UNIT_EPSILON), including precise math builds.
    pub fn exp(self,tol:Real)->Self {
        let v=Vector3::new(self.x,self.y,self.z);
        let theta=v.length();
        let n=v.normalized();
        if (theta as f64)<0.00001 || !((n.length_squared()-1.0).abs()<tol) {
            Self::default()
        } else {
            Self::from_axis_angle(n,theta)
        }
    }
    pub fn from_axis_angle(axis:Vector3,angle:Real)->Self {
        let d=axis.length();
        if d==0.0 {
            return Self::new(0.0,0.0,0.0,0.0)
        }
        let s=(angle*0.5).sin()/d;
        Self::new(axis.x*s,axis.y*s,axis.z*s,(angle*0.5).cos())
    }
    // Godot uses YXZ for Quaternion::from_euler.
    pub fn from_euler(e:Vector3)->Self {
        let a=e.y*0.5;
        let b=e.x*0.5;
        let c=e.z*0.5;
        let (sa,ca)=(a.sin(),a.cos());
        let (sb,cb)=(b.sin(),b.cos());
        let (sc,cc)=(c.sin(),c.cos());
        Self::new(sa*cb*sc+ca*sb*cc,sa*cb*cc-ca*sb*sc,-sa*sb*cc+ca*cb*sc,sa*sb*sc+ca*cb*cc)
    }
    // Select the closest 720-degree phase to preserve animation continuity.
    pub fn get_nearest_log(self,b:Self)->Self {
        let phase=2.0*(std::f64::consts::TAU as Real);
        let neighbor=Vector3::new(b.x,b.y,b.z);
        let axis=Vector3::new(self.x,self.y,self.z);
        let angle=2.0*axis.length().atan2(self.w);
        let axis=if axis.is_zero_approx() {
            neighbor.normalized()
        } else {
            axis.normalized()
        };
        let phases=((neighbor.dot(axis)-angle)*(1.0/phase)).round();
        let n=axis*(angle+phases*phase);
        Self::new(n.x,n.y,n.z,0.0)
    }
    pub fn slerp(self,mut b:Self,t:Real)->Self {
        let mut d=self.dot(b);
        if d<0.0 {
            d=-d;
            b=b.scaled(-1.0);
        }
        let (a,c)=if 1.0-d>CMP_EPSILON {
            let omega=acos(d);
            let s=omega.sin();
            ((((1.0_f64 - t as f64) * omega as f64).sin() / s as f64) as Real, (t * omega).sin() / s)
        } else {
            (1.0-t,t)
        };
        self.blend(b,a,c)
    }
    pub fn slerpni(self,b:Self,t:Real)->Self {
        let d=self.dot(b);
        if d.abs()>0.9999_f32 as Real {
            return self
        }
        let theta=acos(d);
        let s=1.0/theta.sin();
        self.blend(b,((1.0-t)*theta).sin()*s,(t*theta).sin()*s)
    }
    fn blend(self,b:Self,a:Real,c:Real)->Self {
        Self::new(a*self.x+c*b.x,a*self.y+c*b.y,a*self.z+c*b.z,a*self.w+c*b.w)
    }
    pub fn mul(self,b:Self)->Self {
        Self::new(self.w*b.x+self.x*b.w+self.y*b.z-self.z*b.y,self.w*b.y+self.y*b.w+self.z*b.x-self.x*b.z,self.w*b.z+self.z*b.w+self.x*b.y-self.y*b.x,self.w*b.w-self.x*b.x-self.y*b.y-self.z*b.z)
    }
    // Align flip phases, pre-blend, and interpolate in exponential-map space.
    pub fn spherical_cubic(self,b:Self,pre:Self,post:Self,t:Real,times:Option<[Real;3]>,tol:Real)->Self {
        let a=Basis::from_quaternion(self).get_rotation_quaternion();
        let mut p=Basis::from_quaternion(pre).get_rotation_quaternion();
        let mut b=Basis::from_quaternion(b).get_rotation_quaternion();
        let mut q=Basis::from_quaternion(post).get_rotation_quaternion();
        if a.dot(p).is_sign_negative(){p=p.scaled(-1.0);}
        let flip=a.dot(b).is_sign_negative(); if flip{b=b.scaled(-1.0);}
        let flip3=if flip {b.dot(q)<=0.0}else{b.dot(q).is_sign_negative()}; if flip3 {q=q.scaled(-1.0);}
        let blend=a.slerp(b,t).normalized(); let inv=blend.inverse();
        let a=inv.mul(a).log();let b=inv.mul(b).log();let p=inv.mul(p).log();let q=inv.mul(q).log();
        let f=|a,b,p,q| match times {
            Some([bt,pt,qt])=>math_funcs::cubic_interpolate_in_time(a,b,p,q,t,bt,pt,qt),None=>math_funcs::cubic_interpolate(a,b,p,q,t)
        };
        blend.mul(Self::new(f(a.x,b.x,p.x,q.x),f(a.y,b.y,p.y,q.y),f(a.z,b.z,p.z,q.z),0.0).exp(tol))
    }
}

#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_length(a: *const Quaternion) -> Real {
    let a = unsafe { a.read() };
    a.length()
}

#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_is_finite(a: *const Quaternion) -> bool {
    let a = unsafe { a.read() };
    a.is_finite()
}

#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_get_axis(a: *const Quaternion, out: *mut Vector3) {
    let a = unsafe { a.read() };
    let value = a.get_axis(); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_get_angle(a: *const Quaternion) -> Real {
    let a = unsafe { a.read() };
    a.get_angle()
}

#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_normalized(a: *const Quaternion, out: *mut Quaternion) {
    let a = unsafe { a.read() };
    let value = a.normalized(); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_log(a: *const Quaternion, out: *mut Quaternion) {
    let a = unsafe { a.read() };
    let value = a.log(); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_inverse(a: *const Quaternion, out: *mut Quaternion) {
    let a = unsafe { a.read() };
    let value = a.inverse(); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_is_normalized(a: *const Quaternion, tol: Real) -> bool {
    let a = unsafe { a.read() };
    a.is_normalized(tol)
}

#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_exp(a: *const Quaternion, tol: Real, out: *mut Quaternion) {
    let a = unsafe { a.read() };
    let value = a.exp(tol); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_angle_to(a: *const Quaternion, b: *const Quaternion) -> Real {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    a.angle_to(b)
}

#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_is_equal_approx(a: *const Quaternion, b: *const Quaternion) -> bool {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    a.is_equal_approx(b)
}

#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_is_same(a: *const Quaternion, b: *const Quaternion) -> bool {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    a.is_same(b)
}

#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_get_nearest_log(a: *const Quaternion, b: *const Quaternion, out: *mut Quaternion) {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    let value = a.get_nearest_log(b); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_slerp(a: *const Quaternion, b: *const Quaternion, t: Real, out: *mut Quaternion) {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    let value = a.slerp(b,t); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_slerpni(a: *const Quaternion, b: *const Quaternion, t: Real, out: *mut Quaternion) {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    let value = a.slerpni(b,t); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_normalize(a: *mut Quaternion) {
    unsafe { a.write(a.read().normalized()) };
}

#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_from_euler(e: *const Vector3, out: *mut Quaternion) {
    let e = unsafe { e.read() };
    let value = Quaternion::from_euler(e); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_from_axis_angle(axis: *const Vector3, angle: Real, out: *mut Quaternion) {
    let axis = unsafe { axis.read() };
    let value = Quaternion::from_axis_angle(axis,angle); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_spherical_cubic_interpolate(a: *const Quaternion, b: *const Quaternion, pre: *const Quaternion, post: *const Quaternion, t: Real, tol: Real, out: *mut Quaternion) {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    let pre = unsafe { pre.read() };
    let post = unsafe { post.read() };
    let value = a.spherical_cubic(b,pre,post,t,None,tol); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_spherical_cubic_interpolate_in_time(a: *const Quaternion, b: *const Quaternion, pre: *const Quaternion, post: *const Quaternion, t: Real, bt: Real, pt: Real, qt: Real, tol: Real, out: *mut Quaternion) {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    let pre = unsafe { pre.read() };
    let post = unsafe { post.read() };
    let value = a.spherical_cubic(b,pre,post,t,Some([bt,pt,qt]),tol); unsafe { out.write(value); }
}

impl Quaternion {
    pub fn from_shortest_arc(a:Vector3,b:Vector3)->Self {
        #[cfg(feature="double_precision")] const ALMOST_ONE:Real=0.999999999999999;
        #[cfg(not(feature="double_precision"))] const ALMOST_ONE:Real=0.99999975;
        let n0=a.normalized();let n1=b.normalized();let d=n0.dot(n1);
        let q=if d.abs()>ALMOST_ONE {
            if d>=0.0{return Self::default();}
            let axis=n0.cross(if n0.x.abs()<=n0.y.abs()&&n0.x.abs()<=n0.z.abs(){Vector3::new(1.0,0.0,0.0)}else{Vector3::new(0.0,1.0,0.0)}).normalized();
            Self::new(axis.x,axis.y,axis.z,0.0)
    } else {
        let c=n0.cross(n1);
        let s=((1.0+d)*2.0).sqrt();
        let rs=1.0/s;
        Self::new(c.x*rs,c.y*rs,c.z*rs,s*0.5)
    };
        q.normalized()
    }
}
#[no_mangle]
pub unsafe extern "C" fn godot_quaternion_from_shortest_arc(a:*const Vector3,b:*const Vector3,out:*mut Quaternion){let a=unsafe{a.read()};let b=unsafe{b.read()};unsafe{out.write(Quaternion::from_shortest_arc(a,b));}}

#[cfg(test)]
mod tests {
    use super::*;
    fn axis() -> Vector3 { Vector3::new(0.0, 1.0, 0.0) }
    #[test]
    fn identity_and_inverse() {
        let q = Quaternion::from_axis_angle(axis(), 0.8);
        assert!(q.is_normalized(0.00001));
        assert!(q.mul(q.inverse()).is_equal_approx(Quaternion::default()));
    }
    #[test]
    fn log_exp_and_nearest_phase() {
        let q = Quaternion::from_axis_angle(axis(), 0.8);
        assert!(q.log().exp(0.00001).is_equal_approx(q));
        let phase = 2.0 * std::f64::consts::TAU as Real;
        let n = Quaternion::new(0.0, 0.8 + phase, 0.0, 0.0);
        assert!(q.get_nearest_log(n).is_equal_approx(n));
    }
    #[test]
    fn slerp_shortest_path() {
        let a = Quaternion::default();
        let b = Quaternion::from_axis_angle(axis(), 1.2);
        let mid = Quaternion::from_axis_angle(axis(), 0.6);
        assert!(a.slerp(b, 0.5).is_equal_approx(mid));
        assert!(a.slerp(b.scaled(-1.0), 0.5).is_equal_approx(mid));
    }
    #[test]
    fn shortest_arc_opposite_vectors() {
        let a = Vector3::new(1.0, 0.0, 0.0);
        let q = Quaternion::from_shortest_arc(a, -a);
        assert!(q.is_normalized(0.00001));
        assert!(Basis::from_quaternion(q).xform(a).is_equal_approx(-a));
    }
    #[test]
    fn cubic_constant_and_time() {
        let a = Quaternion::from_axis_angle(axis(), 0.4);
        for times in [None, Some([1.0, -1.0, 2.0])] {
            let r = a.spherical_cubic(a, a, a, 0.37, times, 0.00001);
            assert!(Basis::from_quaternion(r).is_equal_approx(Basis::from_quaternion(a)));
        }
    }
    #[test]
    fn euler_yxz_matches_basis() {
        let e = Vector3::new(0.3, -0.4, 0.7);
        assert!(Basis::from_quaternion(Quaternion::from_euler(e)).is_equal_approx(Basis::from_euler(e, 2)));
    }
    #[test]
    fn nonfinite_and_zero_axis() {
        let q = Quaternion::new(Real::NAN, 0.0, 0.0, 1.0);
        assert!(q.is_same(q));
        assert!(!q.is_finite());
        assert_eq!(Quaternion::from_axis_angle(Vector3::ZERO, 1.0), Quaternion::new(0.0,0.0,0.0,0.0));
    }
}
