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

// Ported computational kernels for Rustydot. FFI pointers are borrowed for the
// duration of each synchronous call; C++ retains ownership of engine objects.

use crate::aabb::Real;
use crate::vector3::Vector3;
use core::ffi::c_void;

#[derive(Clone,Copy,Debug)]
pub enum Visit {Skip, Branch(i32,i32), Hit(i32,Vector3), Fail}

/// Depth-first preorder, left before right, exactly as the original stack machine.
fn walk(root:i32,count:i32,mut visit:impl FnMut(i32)->Visit,mut accept:impl FnMut(i32,Vector3))->bool{
    if root<0 || root>=count {return false;}
    let mut stack=vec![root];
    while let Some(node)=stack.pop(){
        if node<0 || node>=count {return false;}
        match visit(node){Visit::Skip=>{},Visit::Fail=>return false,Visit::Hit(face,point)=>accept(face,point),Visit::Branch(left,right)=>{stack.push(right);stack.push(left);}}
    }
    true
}
pub fn trace(root:i32,count:i32,direction:Vector3,mut limit:Real,visit:impl FnMut(i32)->Visit,mut accept:impl FnMut(i32,Vector3))->bool{
    let mut hit=false;
    let ok=walk(root,count,visit,|face,point|{let d=direction.dot(point);if d<limit{limit=d;hit=true;accept(face,point);}});
    ok && hit
}
type VisitFn=unsafe extern "C" fn(*mut c_void,i32,*mut i32,*mut i32,*mut Vector3,*mut i32)->i32;
type AcceptFn=unsafe extern "C" fn(*mut c_void,i32,*const Vector3);
unsafe fn call_visit(context:*mut c_void,node:i32,visit:VisitFn)->Visit{
    let(mut left,mut right,mut face)=(-1,-1,-1);let mut point=Vector3::ZERO;
    match visit(context,node,&mut left,&mut right,&mut point,&mut face){0=>Visit::Skip,1=>Visit::Branch(left,right),2=>Visit::Hit(face,point),_=>Visit::Fail}
}
#[no_mangle] pub unsafe extern "C" fn godot_triangle_mesh_trace(context:*mut c_void,root:i32,count:i32,direction:*const Vector3,limit:Real,visit:VisitFn,accept:AcceptFn)->bool{
    if direction.is_null(){return false;}
    trace(root,count,*direction,limit,|node|call_visit(context,node,visit),|face,point|accept(context,face,&point))
}
#[no_mangle] pub unsafe extern "C" fn godot_triangle_mesh_contains(context:*mut c_void,root:i32,count:i32,visit:VisitFn)->bool{
    walk(root,count,|node|call_visit(context,node,visit),|_,_|{})
}
#[cfg(test)] mod tests {use super::*;#[test] fn nearest_left_tie(){let mut hits=Vec::new();let ok=trace(2,3,Vector3::new(1.0,0.0,0.0),1e20,|i|if i==2{Visit::Branch(0,1)}else{Visit::Hit(i,Vector3::new(1.0,0.0,0.0))},|i,_|hits.push(i));assert!(ok);assert_eq!(hits,vec![0]);}#[test] fn fail(){assert!(!walk(0,1,|_|Visit::Fail,|_,_|{}));}}
