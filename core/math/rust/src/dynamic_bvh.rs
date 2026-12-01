//**************************************************************************
//  dynamic_bvh.rs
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

/**************************************************************************/
/*  dynamic_bvh.h                                                         */
/**************************************************************************/
/*                         This file is part of:                          */
/*                             RUSTYDOT ENGINE                            */
/*                        https://godotengine.org                         */
/**************************************************************************/
/* Copyright (c) 2026-present Rustydot Engine contributors                */
/*                                          (see RUSTYDOT_AUTHORS.md)     */
/* Copyright (c) 2014-present Godot Engine contributors (see AUTHORS.md). */
/* Copyright (c) 2007-2014 Juan Linietsky, Ariel Manzur.                  */
/*                                                                        */
/* Permission is hereby granted, free of charge, to any person obtaining  */
/* a copy of this software and associated documentation files (the        */
/* "Software"), to deal in the Software without restriction, including    */
/* without limitation the rights to use, copy, modify, merge, publish,    */
/* distribute, sublicense, and/or sell copies of the Software, and to     */
/* permit persons to whom the Software is furnished to do so, subject to  */
/* the following conditions:                                              */
/*                                                                        */
/* The above copyright notice and this permission notice shall be         */
/* included in all copies or substantial portions of the Software.        */
/*                                                                        */
/* THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,        */
/* EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF     */
/* MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. */
/* IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY   */
/* CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,   */
/* TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE      */
/* SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.                 */
/**************************************************************************/

// Based on bullet Dbvh

/*
Bullet Continuous Collision Detection and Physics Library
Copyright (c) 2003-2013 Erwin Coumans  http://bulletphysics.org

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/

///DynamicBVH implementation by Nathanael Presson
// The DynamicBVH class implements a fast dynamic bounding volume tree based on axis aligned bounding boxes (aabb tree).

// Altered Rust numerical kernels.
use crate::{aabb::Real, vector3::Vector3};
fn min(a:Real,b:Real)->Real {if a<b {a}else{b}}
fn max(a:Real,b:Real)->Real {if a>b {a}else{b}}
#[no_mangle]
pub unsafe extern "C" fn godot_bvh_contains(amin: *const Vector3, amax: *const Vector3, bmin: *const Vector3, bmax: *const Vector3) -> bool { let (a,b,c,d)=(*amin,*amax,*bmin,*bmax); a.x<=c.x && a.y<=c.y && a.z<=c.z && b.x>=d.x && b.y>=d.y && b.z>=d.z }

#[no_mangle]
pub unsafe extern "C" fn godot_bvh_intersects(amin: *const Vector3, amax: *const Vector3, bmin: *const Vector3, bmax: *const Vector3) -> bool { let (a,b,c,d)=(*amin,*amax,*bmin,*bmax); a.x<=d.x && b.x>=c.x && a.y<=d.y && b.y>=c.y && a.z<=d.z && b.z>=c.z }

#[no_mangle]
pub unsafe extern "C" fn godot_bvh_merge(amin: *const Vector3, amax: *const Vector3, bmin: *const Vector3, bmax: *const Vector3, lo: *mut Vector3, hi: *mut Vector3) { let (a,b,c,d)=(*amin,*amax,*bmin,*bmax); *lo=Vector3::new(min(a.x,c.x),min(a.y,c.y),min(a.z,c.z)); *hi=Vector3::new(max(b.x,d.x),max(b.y,d.y),max(b.z,d.z)); }

#[no_mangle]
pub unsafe extern "C" fn godot_bvh_size(amin: *const Vector3, amax: *const Vector3) -> Real { let e=*amax-*amin; e.x*e.y*e.z+e.x+e.y+e.z }

#[no_mangle]
pub unsafe extern "C" fn godot_bvh_proximity(amin: *const Vector3, amax: *const Vector3, bmin: *const Vector3, bmax: *const Vector3) -> Real { let d=(*amin+*amax)-(*bmin+*bmax); d.x.abs()+d.y.abs()+d.z.abs() }

#[no_mangle]
pub unsafe extern "C" fn godot_bvh_select(amin: *const Vector3, amax: *const Vector3, bmin: *const Vector3, bmax: *const Vector3, cmin: *const Vector3, cmax: *const Vector3, tie: *mut u32) -> i32 { let a=godot_bvh_proximity(amin,amax,bmin,bmax); let b=godot_bvh_proximity(amin,amax,cmin,cmax); if a==b {*tie=(*tie).wrapping_mul(1664525); ((*tie%48271)&1) as i32} else if a<b {0} else {1} }

#[cfg(test)] mod tests {use super::*; #[test] fn touching(){let a=Vector3::new(0.0,0.0,0.0);let b=Vector3::new(1.0,1.0,1.0);let c=Vector3::new(2.0,2.0,2.0);assert!(unsafe{godot_bvh_intersects(&a,&b,&b,&c)});assert!(!unsafe{godot_bvh_contains(&a,&b,&b,&c)});} }
