//**************************************************************************
//  triangle_mesh.rs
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

//! C ABI adapter for the triangle_mesh module.

use super::*;

unsafe fn call_visit(context:*mut c_void,node:i32,visit:VisitFn)->Visit{
    let(mut left,mut right,mut face)=(-1,-1,-1);let mut point=Vector3::ZERO;
    match visit(context,node,&mut left,&mut right,&mut point,&mut face){0=>Visit::Skip,1=>Visit::Branch(left,right),2=>Visit::Hit(face,point),_=>Visit::Fail}
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_triangle_mesh_trace(context:*mut c_void,root:i32,count:i32,direction:*const Vector3,limit:Real,visit:VisitFn,accept:AcceptFn)->bool{
    if direction.is_null(){return false;}
    trace(root,count,*direction,limit,|node|call_visit(context,node,visit),|face,point|accept(context,face,&point))
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_triangle_mesh_contains(context:*mut c_void,root:i32,count:i32,visit:VisitFn)->bool{
    walk(root,count,|node|call_visit(context,node,visit),|_,_|{})
}
