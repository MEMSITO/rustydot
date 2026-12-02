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


/// # Safety
/// nodes is a writable initialized buffer of capacity elements, with leaves
/// initialized in its first count positions. depth must be writable.
#[no_mangle]
pub unsafe extern "C" fn godot_triangle_mesh_build_bvh(nodes:*mut MeshNode,count:usize,capacity:usize,depth:*mut i32)->usize {
    if nodes.is_null() || depth.is_null() || count==0 || count>capacity {return 0;}
    let Some((result,max_depth))=build_bvh(std::slice::from_raw_parts(nodes,count)) else {return 0;};
    if result.len()>capacity {return 0;}
    std::ptr::copy_nonoverlapping(result.as_ptr(),nodes,result.len());
    *depth=max_depth;result.len()
}

unsafe fn borrowed_slice<'a,T>(ptr:*const T,count:usize)->Option<&'a [T]> {
    if count==0 {return Some(&[]);}
    if ptr.is_null() || count>isize::MAX as usize/std::mem::size_of::<T>() {return None;}
    Some(std::slice::from_raw_parts(ptr,count))
}

/// # Safety
/// The input buffers must remain readable, and the output pointers must be
/// writable (optional face/surface pointers may be null). No callbacks occur.
#[no_mangle]
pub unsafe extern "C" fn godot_triangle_mesh_query(nodes:*const MeshNode,node_count:usize,triangles:*const MeshTriangle,triangle_count:usize,
    vertices:*const Vector3,vertex_count:usize,from:*const Vector3,other:*const Vector3,segment:bool,point:*mut Vector3,normal:*mut Vector3,surface:*mut i32,face:*mut i32)->bool {
    if from.is_null() || other.is_null() || point.is_null() || normal.is_null() {return false;}
    let (Some(nodes),Some(triangles),Some(vertices))=(borrowed_slice(nodes,node_count),borrowed_slice(triangles,triangle_count),borrowed_slice(vertices,vertex_count)) else {return false;};
    let Some(hit)=trace_mesh(nodes,triangles,vertices,*from,*other,segment) else {return false;};
    *point=hit.point;*normal=hit.normal;
    if !surface.is_null() {*surface=hit.surface;}
    if !face.is_null() {*face=hit.face;}
    true
}

/// # Safety
/// All inputs must be valid readable buffers of their specified lengths.
#[no_mangle]
pub unsafe extern "C" fn godot_triangle_mesh_query_convex(nodes:*const MeshNode,node_count:usize,triangles:*const MeshTriangle,triangle_count:usize,
    vertices:*const Vector3,vertex_count:usize,planes:*const Plane,plane_count:usize,points:*const Vector3,point_count:usize,scale:*const Transform3D)->bool {
    if scale.is_null() {return false;}
    let (Some(nodes),Some(triangles),Some(vertices),Some(planes),Some(points))=(borrowed_slice(nodes,node_count),borrowed_slice(triangles,triangle_count),borrowed_slice(vertices,vertex_count),borrowed_slice(planes,plane_count),borrowed_slice(points,point_count)) else {return false;};
    mesh_inside_convex(nodes,triangles,vertices,planes,points,*scale)
}
