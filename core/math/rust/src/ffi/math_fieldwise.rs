//**************************************************************************
//  math_fieldwise.rs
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

//! C ABI adapter for the math_fieldwise module.

use super::*;

unsafe fn assign<T:Copy>(kind:u32,field:*const u32,len:usize,sources:*const *const T,targets:*const *mut T,count:usize){
    if len==0 || field.is_null() || sources.is_null() || targets.is_null(){return;}
    let field=core::slice::from_raw_parts(field,len);
    if let Some(i)=field_index(kind,field){if i<count{let s=*sources.add(i);let t=*targets.add(i);if !s.is_null()&&!t.is_null(){*t=*s;}}}
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_fieldwise_assign_real(kind:u32,field:*const u32,len:usize,sources:*const *const Real,targets:*const *mut Real,count:usize){assign(kind,field,len,sources,targets,count)}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_fieldwise_assign_i32(kind:u32,field:*const u32,len:usize,sources:*const *const i32,targets:*const *mut i32,count:usize){assign(kind,field,len,sources,targets,count)}
