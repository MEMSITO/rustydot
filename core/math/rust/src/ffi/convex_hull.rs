//**************************************************************************
//  convex_hull.rs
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
/*  convex_hull.cpp                                                       */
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

/*
 * Based on Godot's patched VHACD-version of Bullet's btConvexHullComputer.
 * See /thirdparty/vhacd/btConvexHullComputer.cpp at 64403ddcab9f1dca2408f0a412a22d899708bbb1
 * In turn, based on /src/LinearMath/btConvexHullComputer.cpp in <https://github.com/bulletphysics/bullet3>
 * at 73b217fb07e7e3ce126caeb28ab3c9ddd0718467
 *
 * Changes:
 * - int32_t is consistently used instead of int in some cases
 * - integrated patch db0d6c92927f5a1358b887f2645c11f3014f0e8a from Bullet (CWE-190 integer overflow in btConvexHullComputer)
 * - adapted to Godot's code style
 * - replaced Bullet's types (e.g. vectors) with Godot's
 * - replaced custom Pool implementation with PagedAllocator
 */

/*
Copyright (c) 2011 Ole Kniemeyer, MAXON, www.maxon.net

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/


//! C ABI adapter for the convex_hull module.

use super::*;

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_hull_mul_signed(a: i64, b: i64, lo: *mut u64, hi: *mut u64) { let v=(a as i128 * b as i128) as u128; *lo=v as u64; *hi=(v>>64) as u64; }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_hull_mul_unsigned(a: u64, b: u64, lo: *mut u64, hi: *mut u64) { let v=a as u128 * b as u128; *lo=v as u64; *hi=(v>>64) as u64; }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_hull_mul_wide(a: u64, b: u64, m: i64, lo: *mut u64, hi: *mut u64) { let v=(((b as u128)<<64)|a as u128).wrapping_mul(m as i128 as u128); *lo=v as u64; *hi=(v>>64) as u64; }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_hull_compare_rational64(s: i32, n: u64, d: u64, t: i32, m: u64, e: u64) -> i32 { if s!=t {return s-t;} if s==0 {return 0;} s*((n as u128*e as u128).cmp(&(d as u128*m as u128)) as i32) }

#[no_mangle]
pub extern "C" fn godot_hull_compare_products(nl:u64,nh:u64,dl:u64,dh:u64,ml:u64,mh:u64,el:u64,eh:u64)->i32 {
    let a=wide_product([nl,nh],[el,eh]); let b=wide_product([dl,dh],[ml,mh]);
    a.iter().rev().cmp(b.iter().rev()) as i32
}

use crate::geometry_3d::ffi::{emit_mesh,EmitVertexArray,EmitMeshFace,EmitMeshEdges};
use core::ffi::c_void;

/// # Safety
/// All inputs and outputs must be valid; output holds count quantized points,
/// axes holds three i32 values. The buffers must not alias.
#[no_mangle]
pub unsafe extern "C" fn godot_hull_quantize(points:*const Vector3,count:usize,center:*mut Vector3,scaling:*mut Vector3,axes:*mut i32,out:*mut QuantizedPoint)->bool{
    if count==0 || count>isize::MAX as usize/core::mem::size_of::<Vector3>() || points.is_null() || center.is_null() || scaling.is_null() || axes.is_null() || out.is_null(){return false;}
    let Some(q)=quantize_points(core::slice::from_raw_parts(points,count)) else{return false;};
    center.write(q.center);scaling.write(q.scaling);
    core::ptr::copy_nonoverlapping(q.axes.as_ptr(),axes,3);
    core::ptr::copy_nonoverlapping(q.points.as_ptr(),out,count);
    true
}

unsafe fn slice_or_empty<'a,T>(ptr:*const T,len:usize)->Option<&'a[T]>{
    if len==0{return Some(&[]);}
    if ptr.is_null() || len>isize::MAX as usize/core::mem::size_of::<T>(){return None;}
    Some(core::slice::from_raw_parts(ptr,len))
}
/// # Safety
/// The arrays are borrowed; callbacks must copy their results synchronously.
#[no_mangle]
pub unsafe extern "C" fn godot_hull_mesh_from_half_edges(vertices:*const Vector3,vertex_count:usize,edges:*const HalfEdge,edge_count:usize,faces:*const i32,face_count:usize,context:*mut c_void,emit_vertices:EmitVertexArray,emit_faces:EmitMeshFace,emit_edges:EmitMeshEdges)->bool{
    let Some(vertices)=slice_or_empty(vertices,vertex_count) else{return false;};
    let Some(edges)=slice_or_empty(edges,edge_count) else{return false;};
    let Some(faces)=slice_or_empty(faces,face_count) else{return false;};
    let Some(mesh)=mesh_from_half_edges(vertices,edges,faces) else{return false;};
    emit_mesh(&mesh,context,emit_vertices,emit_faces,emit_edges);
    true
}
