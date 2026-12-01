//**************************************************************************
//  a_star_grid_2d.rs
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

//! C ABI adapter for the a_star_grid_2d module.

use super::*;

unsafe fn make_mask<'a>(mask:*const bool,len:usize,ox:i32,oy:i32,width:i32,height:i32)->Mask<'a> {
    let cells=if len==0 {&[]} else {std::slice::from_raw_parts(mask,len)};
    Mask{cells,ox,oy,width,height}
}

#[no_mangle]
pub extern "C" fn godot_astar_grid_heuristic(kind:i32,x:i32,y:i32,tx:i32,ty:i32)->Real {
    let dx=tx.wrapping_sub(x).wrapping_abs() as Real;
    let dy=ty.wrapping_sub(y).wrapping_abs() as Real;
    match kind { 0=>(dx*dx+dy*dy).sqrt(), 1=>dx+dy,
        2=>{ let f=(std::f64::consts::SQRT_2-1.0) as Real; if dx<dy {f*dx+dy} else {f*dy+dx} },
        3=>if dx>dy {dx} else {dy}, _=>0.0 }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_astar_grid_jump(mask:*const bool,mask_len:usize,ox:i32,oy:i32,width:i32,height:i32,mode:i32,fx:i32,fy:i32,tx:i32,ty:i32,ex:i32,ey:i32,rx:*mut i32,ry:*mut i32)->bool {
    let mask=make_mask(mask,mask_len,ox,oy,width,height); let w=|p:P|mask.walkable(p);
    if let Some(p)=jump(&w,mode,(fx,fy),(tx,ty),(ex,ey)) {*rx=p.0;*ry=p.1;true} else {false}
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_astar_grid_neighbors(mask:*const bool,mask_len:usize,ox:i32,oy:i32,width:i32,height:i32,mode:i32,x:i32,y:i32,out:*mut i32)->usize {
    let mask=make_mask(mask,mask_len,ox,oy,width,height); let w=|p:P|mask.walkable(p);let (points,count)=neighbors(&w,mode,(x,y));
    for (i,p) in points[..count].iter().enumerate() {*out.add(i*2)=p.0;*out.add(i*2+1)=p.1;}
    count
}


/// # Safety
/// All output pointers must be valid. The returned owner must be released once
/// with godot_astar_grid_storage_free, after all borrowed pointers are unused.
#[no_mangle]
pub unsafe extern "C" fn godot_astar_grid_storage_new(ox: i32, oy: i32, width: i32, height: i32,
    offset: *const crate::vector2::Vector2, cell: *const crate::vector2::Vector2, shape: i32,
    points: *mut *mut GridPoint, solid: *mut *mut bool, solid_len: *mut usize) -> *mut GridStorage {
    if offset.is_null() || cell.is_null() || points.is_null() || solid.is_null() || solid_len.is_null() {
        return std::ptr::null_mut();
    }
    let Some(storage) = GridStorage::new(ox, oy, width, height, *offset, *cell, shape) else { return std::ptr::null_mut(); };
    let mut storage = Box::new(storage);
    *points = if storage.points.is_empty() { std::ptr::null_mut() } else { storage.points.as_mut_ptr() };
    *solid = storage.solid.as_mut_ptr();
    *solid_len = storage.solid.len();
    Box::into_raw(storage)
}

/// # Safety
/// The pointer must be null or an owner returned by storage_new. Release once.
#[no_mangle]
pub unsafe extern "C" fn godot_astar_grid_storage_free(storage: *mut GridStorage) {
    if !storage.is_null() { drop(Box::from_raw(storage)); }
}
