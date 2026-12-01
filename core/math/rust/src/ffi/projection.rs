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

//! C ABI adapter for the projection module.

use super::*;

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_determinant(p: *const Projection) -> Real { (*p).determinant() }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_set_identity(p: *mut Projection) { *p=Projection::identity(); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_set_zero(p: *mut Projection) { *p=Projection::zero(); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_xform(p: *const Projection, v: *const Vector4, out: *mut Vector4) { let v=*v; let a=(*p).xform([v.x,v.y,v.z,v.w]); *out=Vector4::new(a[0],a[1],a[2],a[3]); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_xform_inv(p: *const Projection, v: *const Vector4, out: *mut Vector4) { let v=*v; let a=(*p).xform_inv([v.x,v.y,v.z,v.w]); *out=Vector4::new(a[0],a[1],a[2],a[3]); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_xform4(p: *const Projection, v: *const Plane, out: *mut Plane) { let v=*v; let a=(*p).xform([v.normal.x,v.normal.y,v.normal.z,v.d]); *out=Plane{normal:Vector3::new(a[0],a[1],a[2]),d:a[3]}; }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_invert(p: *mut Projection) -> i32 { match (*p).inverse(){ Ok(v)=>{*p=v;0},Err(pivot)=>pivot } }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_set_orthogonal(p: *mut Projection, l:Real,r:Real,b:Real,t:Real,n:Real,f:Real) { *p=Projection::orthogonal(l,r,b,t,n,f); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_set_frustum(p: *mut Projection, l:Real,r:Real,b:Real,t:Real,n:Real,f:Real) { *p=Projection::frustum(l,r,b,t,n,f); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_set_perspective(p:*mut Projection, radians:Real,aspect:Real,n:Real,f:Real) { if let Some(v)=Projection::perspective(radians,aspect,n,f){*p=v;} }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_flip_y(p:*mut Projection) { for x in &mut (*p).columns[1] {*x=-*x;} }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_is_same(a:*const Projection,b:*const Projection) -> bool { let a=*a;let b=*b;(0..4).all(|i|(0..4).all(|j|{let x=a.columns[i][j];let y=b.columns[i][j];x==y || (x.is_nan()&&y.is_nan())})) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_set_depth_correction(p:*mut Projection,flip:bool,reverse:bool,remap:bool) { let mut v=Projection::identity();v.columns[1][1]=if flip{-1.0}else{1.0};v.columns[2][2]=(if reverse{-1.0}else{1.0})*(if remap{0.5}else{1.0});v.columns[3][2]=if remap{0.5}else{0.0};*p=v; }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_set_light_bias(p:*mut Projection) { *p=Projection{columns:[[0.5,0.0,0.0,0.0],[0.0,0.5,0.0,0.0],[0.0,0.0,0.5,0.0],[0.5,0.5,0.5,1.0]]}; }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_set_light_atlas_rect(p:*mut Projection,x:Real,y:Real,w:Real,h:Real) { *p=Projection{columns:[[w,0.0,0.0,0.0],[0.0,h,0.0,0.0],[0.0,0.0,1.0,0.0],[x,y,0.0,1.0]]}; }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_make_scale(p:*mut Projection,x:Real,y:Real,z:Real) { let mut v=Projection::identity();v.columns[0][0]=x;v.columns[1][1]=y;v.columns[2][2]=z;*p=v; }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_scale_translate_to_fit(p:*mut Projection,pos:*const Vector3,size:*const Vector3) { let lo=*pos;let hi=lo+*size;let mut v=Projection::identity();for i in 0..3{let a=lo.get(i);let b=hi.get(i);v.columns[i][i]=2.0/(b-a);v.columns[3][i]=-(b+a)/(b-a);}*p=v; }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_add_jitter_offset(p:*mut Projection,x:Real,y:Real) { (*p).columns[3][0]+=x;(*p).columns[3][1]+=y; }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_adjust_perspective_znear(p:*mut Projection,n:Real,f:Real) { let dz=f-n;(*p).columns[2][2]=-(f+n)/dz;(*p).columns[3][2]=-2.0*n*f/dz; }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_get_z_far(p:*const Projection)->Real {let c=(*p).columns;(c[3][3]-c[3][2])/(c[2][3]-c[2][2])}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_get_z_near(p:*const Projection)->Real {let c=(*p).columns;(c[3][3]+c[3][2])/(c[2][3]+c[2][2])}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_get_aspect(p:*const Projection)->Real {let c=(*p).columns;c[1][1]/c[0][0]}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_get_lod_multiplier(p:*const Projection)->Real {let c=(*p).columns;2.0/c[0][0]}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_is_orthogonal(p:*const Projection)->bool {let c=(*p).columns;c[2][3]==0.0}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_get_plane(p:*const Projection,plane:i32,out:*mut Plane){*out=(*p).projection_plane(plane);}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_projection_half_extents(p:*const Projection,z:Real,out:*mut crate::vector2::Vector2){let c=(*p).columns;let w=-z*c[2][3]+c[3][3];*out=crate::vector2::Vector2::new(w/c[0][0],w/c[1][1]);}
