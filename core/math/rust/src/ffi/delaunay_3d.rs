//**************************************************************************
//  delaunay_3d.rs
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

//! R128 remains in the original C++ adapter. Handles are owned by RAII guards.
use super::*;
use core::ffi::c_void;

type Make = unsafe extern "C" fn(*mut c_void, *const u32, bool, *mut i32) -> *mut c_void;
type Contains = unsafe extern "C" fn(*mut c_void, *const c_void, u32) -> bool;
type Destroy = unsafe extern "C" fn(*mut c_void);
type Emit = unsafe extern "C" fn(*mut c_void, *const u32, usize);

struct SphereHandle { ptr: *mut c_void, destroy: Destroy }
impl Drop for SphereHandle {
    fn drop(&mut self) { unsafe { (self.destroy)(self.ptr); } }
}

/// # Safety
/// Points and grid positions are borrowed for this call. `make` returns unique
/// handles; `destroy` releases them. Output is a flat array of four u32 per
/// simplex, borrowed only during `emit`. C++ callbacks must not unwind.
#[no_mangle]
pub unsafe extern "C" fn godot_delaunay_3d_tetrahedralize(
    points: *const Vector3, original: *const Vector3, positions: *const Vector3i,
    count: usize, context: *mut c_void, make: Make, contains: Contains, destroy: Destroy, emit: Emit,
) -> bool {
    if count < 4 { return true; }
    let Some(total)=count.checked_add(4) else { return false; };
    if points.is_null() || original.is_null() || positions.is_null() || total>isize::MAX as usize/core::mem::size_of::<Vector3>() || count>isize::MAX as usize/core::mem::size_of::<Vector3i>() { return false; }
    let points=core::slice::from_raw_parts(points,total);
    let original=core::slice::from_raw_parts(original,count);
    let positions=core::slice::from_raw_parts(positions,count);
    let result=tetrahedralize_topology(points,original,positions,|ids,root| {
        let mut bounds=[0_i32;6];
        let ptr=make(context,ids.as_ptr(),root,bounds.as_mut_ptr());
        if ptr.is_null() { return None; }
        Some((SphereHandle{ptr,destroy},GridBounds{min:[bounds[0],bounds[1],bounds[2]],max:[bounds[3],bounds[4],bounds[5]]}))
    }, |sphere,id|contains(context,sphere.ptr,id));
    let Some(result)=result else { return false; };
    if !result.is_empty() { emit(context,result.as_ptr().cast(),result.len()); }
    true
}
