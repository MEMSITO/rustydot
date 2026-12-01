//**************************************************************************
//  transform_interpolator.rs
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

use crate::aabb::{Real,CMP_EPSILON};
use crate::basis::Basis;
use crate::quaternion::Quaternion;
use crate::vector3::Vector3;

pub fn normalize(v:&mut Vector3)->Real {let l2=v.length_squared(); if l2==0.0 {*v=Vector3::ZERO;return 0.0;}let l=l2.sqrt();*v=*v/l;l}
pub fn orthonormalize(b:&mut Basis)->Vector3 { let(mut x,mut y,mut z)=(b.column(0),b.column(1),b.column(2));let lx=normalize(&mut x);y=y-x*x.dot(y);let ly=normalize(&mut y);z=z-x*x.dot(z)-y*y.dot(z);let lz=normalize(&mut z);*b=Basis::from_columns(x,y,z);Vector3::new(lx,ly,lz) }
pub fn linear(a:Basis,b:Basis,t:Real)->Basis { let mut r=a.lerp(b,t);let small=0.0001f32 as Real;for i in 0..3 {if r.rows[i].length_squared()<small*small{r.rows[i].set(i,small);}}r }
pub fn checksum(origin:Vector3,b:Basis)->Real {fn sum(v:Vector3)->Real{v.x+v.y+v.z}sum(origin)-sum(b.rows[0])+sum(b.rows[1])-sum(b.rows[2])}
pub fn quat_slerp(a:Quaternion,b:Quaternion,t:Real)->Quaternion {let mut cos=a.dot(b);let to=if cos<0.0{cos=-cos;b.scaled(-1.0)}else{b};let (s0,s1)=if 1.0-cos>CMP_EPSILON {let omega=cos.acos();let sin=omega.sin();(((1.0-t)*omega).sin()/sin,(t*omega).sin()/sin)}else{(1.0-t,t)};Quaternion::new(s0*a.x+s1*to.x,s0*a.y+s1*to.y,s0*a.z+s1*to.z,s0*a.w+s1*to.w)}
pub fn basis_slerp(a:Basis,b:Basis,t:Real)->Basis {Basis::from_quaternion(quat_slerp(a.get_quaternion(),b.get_quaternion(),t))}
pub fn scaled_slerp(mut a:Basis,mut b:Basis,t:Real)->Basis {let la=orthonormalize(&mut a);let lb=orthonormalize(&mut b);basis_slerp(a,b,t).scaled_local(la+(lb-la)*t)}
#[no_mangle]
pub unsafe extern "C" fn godot_transform_interpolator_linear(a:*const Basis,b:*const Basis,out:*mut Basis,t:Real) { *out=linear(*a,*b,t); }
#[no_mangle]
pub unsafe extern "C" fn godot_transform_interpolator_normalize(v:*mut Vector3) -> Real { normalize(&mut *v) }
#[no_mangle]
pub unsafe extern "C" fn godot_transform_interpolator_orthonormalize(b:*mut Basis,out:*mut Vector3) { *out=orthonormalize(&mut *b); }
#[no_mangle]
pub unsafe extern "C" fn godot_transform_interpolator_basis_to_quat(b:*const Basis,out:*mut Quaternion) { *out=(*b).get_quaternion(); }
#[no_mangle]
pub unsafe extern "C" fn godot_transform_interpolator_quat_slerp(a:*const Quaternion,b:*const Quaternion,out:*mut Quaternion,t:Real) { *out=quat_slerp(*a,*b,t); }
#[no_mangle]
pub unsafe extern "C" fn godot_transform_interpolator_basis_slerp(a:*const Basis,b:*const Basis,out:*mut Basis,t:Real) { *out=basis_slerp(*a,*b,t); }
#[no_mangle]
pub unsafe extern "C" fn godot_transform_interpolator_scaled_slerp(a:*const Basis,b:*const Basis,out:*mut Basis,t:Real) { *out=scaled_slerp(*a,*b,t); }
#[no_mangle]
pub unsafe extern "C" fn godot_transform_interpolator_checksum(origin:*const Vector3,basis:*const Basis) -> Real { checksum(*origin,*basis) }
#[cfg(test)] mod tests {use super::*;#[test] fn normalization(){let mut b=Basis::from_scale(Vector3::new(2.0,3.0,4.0));assert_eq!(orthonormalize(&mut b),Vector3::new(2.0,3.0,4.0));assert!(b.is_equal_approx(Basis::default()));}#[test] fn zero_guard(){let a=Basis::new([[0.0;3];3]);let b=linear(a,a,0.5);assert!(b.rows[0].x>0.0);assert!(b.rows[1].y>0.0);assert!(b.rows[2].z>0.0);}}

#[no_mangle]
pub unsafe extern "C" fn godot_transform_interpolator_origin(a:*const Vector3,b:*const Vector3,out:*mut Vector3,t:Real){let a=*a;let b=*b;*out=a+(b-a)*t;}
