//**************************************************************************
//  quick_hull.rs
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

//! C ABI adapter for the quick_hull module.

use super::*;

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_quick_hull_expand(points:*const Vector3,count:usize,center:*const Vector3,planes:*const Plane,indices:*const u32,outside_offsets:*const u32,outside:*const i32,outside_count:usize,tolerance:Real,stop:u32,context:*mut c_void,make_plane:MakePlane,emit:EmitFace)->bool{
    if count==0 || count>i32::MAX as usize || points.is_null() || center.is_null() || planes.is_null() || indices.is_null() || outside_offsets.is_null() || outside_count>count {return false;}
    let pts=core::slice::from_raw_parts(points,count);
    let indices=core::slice::from_raw_parts(indices,12);if indices.iter().any(|&i|i as usize>=count){return false;}
    let planes=core::slice::from_raw_parts(planes,4);
    let offsets=core::slice::from_raw_parts(outside_offsets,5);
    if offsets[0]!=0 || offsets[4] as usize!=outside_count || offsets.windows(2).any(|p|p[0]>p[1]){return false;}
    let outside=if outside_count==0 {&[][..]} else {if outside.is_null(){return false;}core::slice::from_raw_parts(outside,outside_count)};
    if outside.iter().any(|&i|i<0 || i as usize>=count){return false;}
    let initial=(0..4).map(|i|{
        let mut f=HullFace::new(planes[i],[indices[3*i],indices[3*i+1],indices[3*i+2]]);
        f.outside=outside[offsets[i] as usize..offsets[i+1] as usize].iter().map(|&j|j as usize).collect();f
    }).collect();
    let Some(faces)=expand_sorted(pts,*center,initial,tolerance,stop,|a,b,c|{let mut p=Plane::default();make_plane(&a,&b,&c,&mut p);p}) else{return false;};
    for f in faces{emit(context,&f.plane,f.vertices[0],f.vertices[1],f.vertices[2]);}true
}

use crate::geometry_3d::ffi::{emit_mesh,EmitVertexArray,EmitMeshFace,EmitMeshEdges};

/// # Safety
/// Points are borrowed for this call. Callbacks must copy their outputs and
/// must not unwind. Status: 0 success, 1 cannot create, 2 invalid topology.
#[no_mangle]
pub unsafe extern "C" fn godot_quick_hull_build(points: *const Vector3, count: usize, epsilon: Real, stop: u32, context: *mut c_void, vertices: EmitVertexArray, faces: EmitMeshFace, edges: EmitMeshEdges) -> i32 {
    if count==0 || points.is_null() || count>isize::MAX as usize/core::mem::size_of::<Vector3>() {return 1;}
    match build(core::slice::from_raw_parts(points,count),epsilon,stop) {
        Ok(mesh)=>{emit_mesh(&mesh,context,vertices,faces,edges);0},
        Err(HullError::CannotCreate)=>1,
        Err(HullError::InvalidTopology)=>2,
    }
}
