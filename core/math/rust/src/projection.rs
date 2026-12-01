//**************************************************************************
//  projection.rs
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
use crate::vector4::Vector4;
use crate::vector3::Vector3;
use crate::plane::Plane;

/// Column-major 4x4 projection, identical to the C++ layout.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Projection { pub columns: [[Real; 4]; 4] }
impl Default for Projection { fn default() -> Self { Self::identity() } }
impl Projection {
    pub const fn identity() -> Self { Self { columns: [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]] } }
    pub const fn zero() -> Self { Self { columns: [[0.0;4];4] } }
    pub fn determinant(self) -> Real { let columns = self.columns;
columns[0][3] * columns[1][2] * columns[2][1] * columns[3][0] - columns[0][2] * columns[1][3] * columns[2][1] * columns[3][0] -
			columns[0][3] * columns[1][1] * columns[2][2] * columns[3][0] + columns[0][1] * columns[1][3] * columns[2][2] * columns[3][0] +
			columns[0][2] * columns[1][1] * columns[2][3] * columns[3][0] - columns[0][1] * columns[1][2] * columns[2][3] * columns[3][0] -
			columns[0][3] * columns[1][2] * columns[2][0] * columns[3][1] + columns[0][2] * columns[1][3] * columns[2][0] * columns[3][1] +
			columns[0][3] * columns[1][0] * columns[2][2] * columns[3][1] - columns[0][0] * columns[1][3] * columns[2][2] * columns[3][1] -
			columns[0][2] * columns[1][0] * columns[2][3] * columns[3][1] + columns[0][0] * columns[1][2] * columns[2][3] * columns[3][1] +
			columns[0][3] * columns[1][1] * columns[2][0] * columns[3][2] - columns[0][1] * columns[1][3] * columns[2][0] * columns[3][2] -
			columns[0][3] * columns[1][0] * columns[2][1] * columns[3][2] + columns[0][0] * columns[1][3] * columns[2][1] * columns[3][2] +
			columns[0][1] * columns[1][0] * columns[2][3] * columns[3][2] - columns[0][0] * columns[1][1] * columns[2][3] * columns[3][2] -
			columns[0][2] * columns[1][1] * columns[2][0] * columns[3][3] + columns[0][1] * columns[1][2] * columns[2][0] * columns[3][3] +
			columns[0][2] * columns[1][0] * columns[2][1] * columns[3][3] - columns[0][0] * columns[1][2] * columns[2][1] * columns[3][3] -
			columns[0][1] * columns[1][0] * columns[2][2] * columns[3][3] + columns[0][0] * columns[1][1] * columns[2][2] * columns[3][3]
    }
    pub fn xform(self, v: [Real;4]) -> [Real;4] { let c=self.columns; std::array::from_fn(|i| c[0][i]*v[0]+c[1][i]*v[1]+c[2][i]*v[2]+c[3][i]*v[3]) }
    pub fn xform_inv(self, v: [Real;4]) -> [Real;4] { let c=self.columns; std::array::from_fn(|i| c[i][0]*v[0]+c[i][1]*v[1]+c[i][2]*v[2]+c[i][3]*v[3]) }
    pub fn orthogonal(l:Real,r:Real,b:Real,t:Real,n:Real,f:Real)->Self {
        let mut p=Self::identity(); let c=&mut p.columns;
        c[0][0]=(2.0f64/((r-l) as f64)) as Real; c[3][0]=-((r+l)/(r-l)); c[1][1]=(2.0f64/((t-b) as f64)) as Real; c[3][1]=-((t+b)/(t-b)); c[2][2]=(-2.0f64/((f-n) as f64)) as Real; c[3][2]=-((f+n)/(f-n)); p
    }
    pub fn frustum(l:Real,r:Real,b:Real,t:Real,n:Real,f:Real)->Self {
        Self{columns:[[2.0*n/(r-l),0.0,0.0,0.0],[0.0,2.0*n/(t-b),0.0,0.0],[(r+l)/(r-l),(t+b)/(t-b),-(f+n)/(f-n),-1.0],[0.0,0.0,-2.0*f*n/(f-n),0.0]]}
    }
    pub fn perspective(radians:Real,aspect:Real,n:Real,f:Real)->Option<Self> {
        let delta=f-n; let sine=radians.sin(); if delta==0.0 || sine==0.0 || aspect==0.0 {return None;}
        let cot=radians.cos()/sine; let mut p=Self::identity(); let c=&mut p.columns;
        c[0][0]=cot/aspect;c[1][1]=cot;c[2][2]=-(f+n)/delta;c[2][3]=-1.0;c[3][2]=-2.0*n*f/delta;c[3][3]=0.0;Some(p)
    }
    // Adapted from Mesa util_invert_mat4x4, MIT, Copyright 2008 VMware, Inc., Jacques Leroy.
    // Preserve original elimination order and pivot checks; no writes on failure.
    pub fn inverse(self)->Result<Self,i32> {
        let mut out=Self::zero();
        let (mut r0,mut r1,mut r2,mut r3)=([0.0;8],[0.0;8],[0.0;8],[0.0;8]);
        let (mut m0,mut m1,mut m2,mut m3,mut s): (Real,Real,Real,Real,Real);
r0[0] = self.columns[0][0];
	r0[1] = self.columns[1][0];
	r0[2] = self.columns[2][0];
	r0[3] = self.columns[3][0];
	r0[4] = 1.0;
	r0[5] = 0.0;
	r0[6] = 0.0;
	r0[7] = 0.0;

	r1[0] = self.columns[0][1];
	r1[1] = self.columns[1][1];
	r1[2] = self.columns[2][1];
	r1[3] = self.columns[3][1];
	r1[5] = 1.0;
	r1[4] = 0.0;
	r1[6] = 0.0;
	r1[7] = 0.0;

	r2[0] = self.columns[0][2];
	r2[1] = self.columns[1][2];
	r2[2] = self.columns[2][2];
	r2[3] = self.columns[3][2];
	r2[6] = 1.0;
	r2[4] = 0.0;
	r2[5] = 0.0;
	r2[7] = 0.0;

	r3[0] = self.columns[0][3];
	r3[1] = self.columns[1][3];
	r3[2] = self.columns[2][3];
	r3[3] = self.columns[3][3];

	r3[7] = 1.0;
	r3[4] = 0.0;
	r3[5] = 0.0;
	r3[6] = 0.0;


	if r3[0].abs() > r2[0].abs() {
		core::mem::swap(&mut r3, &mut r2);
	}
	if r2[0].abs() > r1[0].abs() {
		core::mem::swap(&mut r2, &mut r1);
	}
	if r1[0].abs() > r0[0].abs() {
		core::mem::swap(&mut r1, &mut r0);
	}
	if r0[0] == 0.0 { return Err(1); }


	m1 = r1[0] / r0[0];
	m2 = r2[0] / r0[0];
	m3 = r3[0] / r0[0];
	s = r0[1];
	r1[1] -= m1 * s;
	r2[1] -= m2 * s;
	r3[1] -= m3 * s;
	s = r0[2];
	r1[2] -= m1 * s;
	r2[2] -= m2 * s;
	r3[2] -= m3 * s;
	s = r0[3];
	r1[3] -= m1 * s;
	r2[3] -= m2 * s;
	r3[3] -= m3 * s;
	s = r0[4];
	if s != 0.0 {
		r1[4] -= m1 * s;
		r2[4] -= m2 * s;
		r3[4] -= m3 * s;
	}
	s = r0[5];
	if s != 0.0 {
		r1[5] -= m1 * s;
		r2[5] -= m2 * s;
		r3[5] -= m3 * s;
	}
	s = r0[6];
	if s != 0.0 {
		r1[6] -= m1 * s;
		r2[6] -= m2 * s;
		r3[6] -= m3 * s;
	}
	s = r0[7];
	if s != 0.0 {
		r1[7] -= m1 * s;
		r2[7] -= m2 * s;
		r3[7] -= m3 * s;
	}


	if r3[1].abs() > r2[1].abs() {
		core::mem::swap(&mut r3, &mut r2);
	}
	if r2[1].abs() > r1[1].abs() {
		core::mem::swap(&mut r2, &mut r1);
	}
	if r1[1] == 0.0 { return Err(2); }


	m2 = r2[1] / r1[1];
	m3 = r3[1] / r1[1];
	r2[2] -= m2 * r1[2];
	r3[2] -= m3 * r1[2];
	r2[3] -= m2 * r1[3];
	r3[3] -= m3 * r1[3];
	s = r1[4];
	if 0.0 != s {
		r2[4] -= m2 * s;
		r3[4] -= m3 * s;
	}
	s = r1[5];
	if 0.0 != s {
		r2[5] -= m2 * s;
		r3[5] -= m3 * s;
	}
	s = r1[6];
	if 0.0 != s {
		r2[6] -= m2 * s;
		r3[6] -= m3 * s;
	}
	s = r1[7];
	if 0.0 != s {
		r2[7] -= m2 * s;
		r3[7] -= m3 * s;
	}


	if r3[2].abs() > r2[2].abs() {
		core::mem::swap(&mut r3, &mut r2);
	}
	if r2[2] == 0.0 { return Err(3); }


	m3 = r3[2] / r2[2];
	r3[3] -= m3 * r2[3];
	r3[4] -= m3 * r2[4];
	r3[5] -= m3 * r2[5];
	r3[6] -= m3 * r2[6];
	r3[7] -= m3 * r2[7];


	if r3[3] == 0.0 { return Err(4); }

	s = 1.0 / r3[3];
	r3[4] *= s;
	r3[5] *= s;
	r3[6] *= s;
	r3[7] *= s;

	m2 = r2[3];
	s = 1.0 / r2[2];
	r2[4] = s * (r2[4] - r3[4] * m2);
	r2[5] = s * (r2[5] - r3[5] * m2);
	r2[6] = s * (r2[6] - r3[6] * m2);
	r2[7] = s * (r2[7] - r3[7] * m2);
	m1 = r1[3];
	r1[4] -= r3[4] * m1;
	r1[5] -= r3[5] * m1;
	r1[6] -= r3[6] * m1;
	r1[7] -= r3[7] * m1;
	m0 = r0[3];
	r0[4] -= r3[4] * m0;
	r0[5] -= r3[5] * m0;
	r0[6] -= r3[6] * m0;
	r0[7] -= r3[7] * m0;

	m1 = r1[2];
	s = 1.0 / r1[1];
	r1[4] = s * (r1[4] - r2[4] * m1);
	r1[5] = s * (r1[5] - r2[5] * m1);
	r1[6] = s * (r1[6] - r2[6] * m1);
	r1[7] = s * (r1[7] - r2[7] * m1);
	m0 = r0[2];
	r0[4] -= r2[4] * m0;
	r0[5] -= r2[5] * m0;
	r0[6] -= r2[6] * m0;
	r0[7] -= r2[7] * m0;

	m0 = r0[1];
	s = 1.0 / r0[0];
	r0[4] = s * (r0[4] - r1[4] * m0);
	r0[5] = s * (r0[5] - r1[5] * m0);
	r0[6] = s * (r0[6] - r1[6] * m0);
	r0[7] = s * (r0[7] - r1[7] * m0);

	out.columns[0][0] = r0[4];
	out.columns[1][0] = r0[5];
	out.columns[2][0] = r0[6];
	out.columns[3][0] = r0[7];
	out.columns[0][1] = r1[4];
	out.columns[1][1] = r1[5];
	out.columns[2][1] = r1[6];
	out.columns[3][1] = r1[7];
	out.columns[0][2] = r2[4];
	out.columns[1][2] = r2[5];
	out.columns[2][2] = r2[6];
	out.columns[3][2] = r2[7];
	out.columns[0][3] = r3[4];
	out.columns[1][3] = r3[5];
	out.columns[2][3] = r3[6];
	out.columns[3][3] = r3[7];


        Ok(out)
    }
}
#[no_mangle]
pub unsafe extern "C" fn godot_projection_determinant(p: *const Projection) -> Real { (*p).determinant() }
#[no_mangle]
pub unsafe extern "C" fn godot_projection_set_identity(p: *mut Projection) { *p=Projection::identity(); }
#[no_mangle]
pub unsafe extern "C" fn godot_projection_set_zero(p: *mut Projection) { *p=Projection::zero(); }
#[no_mangle]
pub unsafe extern "C" fn godot_projection_xform(p: *const Projection, v: *const Vector4, out: *mut Vector4) { let v=*v; let a=(*p).xform([v.x,v.y,v.z,v.w]); *out=Vector4::new(a[0],a[1],a[2],a[3]); }
#[no_mangle]
pub unsafe extern "C" fn godot_projection_xform_inv(p: *const Projection, v: *const Vector4, out: *mut Vector4) { let v=*v; let a=(*p).xform_inv([v.x,v.y,v.z,v.w]); *out=Vector4::new(a[0],a[1],a[2],a[3]); }
#[no_mangle]
pub unsafe extern "C" fn godot_projection_xform4(p: *const Projection, v: *const Plane, out: *mut Plane) { let v=*v; let a=(*p).xform([v.normal.x,v.normal.y,v.normal.z,v.d]); *out=Plane{normal:Vector3::new(a[0],a[1],a[2]),d:a[3]}; }
#[no_mangle]
pub unsafe extern "C" fn godot_projection_invert(p: *mut Projection) -> i32 { match (*p).inverse(){ Ok(v)=>{*p=v;0},Err(pivot)=>pivot } }
#[no_mangle]
pub unsafe extern "C" fn godot_projection_set_orthogonal(p: *mut Projection, l:Real,r:Real,b:Real,t:Real,n:Real,f:Real) { *p=Projection::orthogonal(l,r,b,t,n,f); }
#[no_mangle]
pub unsafe extern "C" fn godot_projection_set_frustum(p: *mut Projection, l:Real,r:Real,b:Real,t:Real,n:Real,f:Real) { *p=Projection::frustum(l,r,b,t,n,f); }
#[no_mangle]
pub unsafe extern "C" fn godot_projection_set_perspective(p:*mut Projection, radians:Real,aspect:Real,n:Real,f:Real) { if let Some(v)=Projection::perspective(radians,aspect,n,f){*p=v;} }
#[no_mangle]
pub unsafe extern "C" fn godot_projection_flip_y(p:*mut Projection) { for x in &mut (*p).columns[1] {*x=-*x;} }
#[no_mangle]
pub unsafe extern "C" fn godot_projection_is_same(a:*const Projection,b:*const Projection) -> bool { let a=*a;let b=*b;(0..4).all(|i|(0..4).all(|j|{let x=a.columns[i][j];let y=b.columns[i][j];x==y || (x.is_nan()&&y.is_nan())})) }
#[no_mangle]
pub unsafe extern "C" fn godot_projection_set_depth_correction(p:*mut Projection,flip:bool,reverse:bool,remap:bool) { let mut v=Projection::identity();v.columns[1][1]=if flip{-1.0}else{1.0};v.columns[2][2]=(if reverse{-1.0}else{1.0})*(if remap{0.5}else{1.0});v.columns[3][2]=if remap{0.5}else{0.0};*p=v; }
#[no_mangle]
pub unsafe extern "C" fn godot_projection_set_light_bias(p:*mut Projection) { *p=Projection{columns:[[0.5,0.0,0.0,0.0],[0.0,0.5,0.0,0.0],[0.0,0.0,0.5,0.0],[0.5,0.5,0.5,1.0]]}; }
#[no_mangle]
pub unsafe extern "C" fn godot_projection_set_light_atlas_rect(p:*mut Projection,x:Real,y:Real,w:Real,h:Real) { *p=Projection{columns:[[w,0.0,0.0,0.0],[0.0,h,0.0,0.0],[0.0,0.0,1.0,0.0],[x,y,0.0,1.0]]}; }
#[no_mangle]
pub unsafe extern "C" fn godot_projection_make_scale(p:*mut Projection,x:Real,y:Real,z:Real) { let mut v=Projection::identity();v.columns[0][0]=x;v.columns[1][1]=y;v.columns[2][2]=z;*p=v; }
#[no_mangle]
pub unsafe extern "C" fn godot_projection_scale_translate_to_fit(p:*mut Projection,pos:*const Vector3,size:*const Vector3) { let lo=*pos;let hi=lo+*size;let mut v=Projection::identity();for i in 0..3{let a=lo.get(i);let b=hi.get(i);v.columns[i][i]=2.0/(b-a);v.columns[3][i]=-(b+a)/(b-a);}*p=v; }
#[no_mangle]
pub unsafe extern "C" fn godot_projection_add_jitter_offset(p:*mut Projection,x:Real,y:Real) { (*p).columns[3][0]+=x;(*p).columns[3][1]+=y; }
#[no_mangle]
pub unsafe extern "C" fn godot_projection_adjust_perspective_znear(p:*mut Projection,n:Real,f:Real) { let dz=f-n;(*p).columns[2][2]=-(f+n)/dz;(*p).columns[3][2]=-2.0*n*f/dz; }

const _: () = assert!(core::mem::size_of::<Projection>() == 16*core::mem::size_of::<Real>());
#[cfg(test)] mod tests { use super::*;
#[test] fn identity() { let p=Projection::identity(); assert_eq!(p.determinant(),1.0); assert_eq!(p.inverse().unwrap(),p); assert_eq!(p.xform([1.0,2.0,3.0,1.0]),[1.0,2.0,3.0,1.0]); }
#[test] fn singular() { assert!(Projection::zero().inverse().is_err()); }
#[test] fn invert_frustum() { let p=Projection::frustum(-1.0,1.0,-1.0,1.0,1.0,10.0);let v=[2.0,3.0,4.0,1.0];let out=p.inverse().unwrap().xform(p.xform(v));for i in 0..4 {assert!((out[i]-v[i]).abs()<0.0001);} }
}

#[no_mangle]
pub unsafe extern "C" fn godot_projection_get_z_far(p:*const Projection)->Real {let c=(*p).columns;(c[3][3]-c[3][2])/(c[2][3]-c[2][2])}

#[no_mangle]
pub unsafe extern "C" fn godot_projection_get_z_near(p:*const Projection)->Real {let c=(*p).columns;(c[3][3]+c[3][2])/(c[2][3]+c[2][2])}

#[no_mangle]
pub unsafe extern "C" fn godot_projection_get_aspect(p:*const Projection)->Real {let c=(*p).columns;c[1][1]/c[0][0]}

#[no_mangle]
pub unsafe extern "C" fn godot_projection_get_lod_multiplier(p:*const Projection)->Real {let c=(*p).columns;2.0/c[0][0]}

#[no_mangle]
pub unsafe extern "C" fn godot_projection_is_orthogonal(p:*const Projection)->bool {let c=(*p).columns;c[2][3]==0.0}

impl Projection {
    pub fn projection_plane(self, which:i32)->Plane {
        let (axis,positive)=match which{0=>(2,true),1=>(2,false),2=>(0,true),3=>(1,false),4=>(0,false),5=>(1,true),_=>return Plane::default()};
        let c=self.columns;
        let a:[Real;4]=std::array::from_fn(|i|if positive{c[i][3]+c[i][axis]}else{c[i][3]-c[i][axis]});
        let mut p=Plane::from_normal_d(Vector3::new(-a[0],-a[1],-a[2]),a[3]);p.normalize();p
    }
}
#[no_mangle]
pub unsafe extern "C" fn godot_projection_get_plane(p:*const Projection,plane:i32,out:*mut Plane){*out=(*p).projection_plane(plane);}

#[no_mangle]
pub unsafe extern "C" fn godot_projection_half_extents(p:*const Projection,z:Real,out:*mut crate::vector2::Vector2){let c=(*p).columns;let w=-z*c[2][3]+c[3][3];*out=crate::vector2::Vector2::new(w/c[0][0],w/c[1][1]);}
