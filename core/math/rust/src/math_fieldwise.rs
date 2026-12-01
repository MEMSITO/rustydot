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

// Ported computational kernels for Rustydot. FFI pointers are borrowed for the
// duration of each synchronous call; C++ retains ownership of engine objects.

use crate::aabb::Real;
fn field_index(kind:u32, field:&[u32])->Option<usize>{
    let names:&[&[u8]]=match kind {
        0 => &[b"x", b"y"],
        1 => &[b"x", b"y"],
        2 => &[b"x", b"y", b"w", b"h"],
        3 => &[b"x", b"y", b"w", b"h"],
        4 => &[b"x", b"y", b"z"],
        5 => &[b"x", b"y", b"z"],
        6 => &[b"x", b"y", b"z", b"w"],
        7 => &[b"x", b"y", b"z", b"w"],
        8 => &[b"x", b"y", b"z", b"d"],
        9 => &[b"x", b"y", b"z", b"w"],
        10 => &[b"px", b"py", b"pz", b"sx", b"sy", b"sz"],
        11 => &[b"xx", b"xy", b"yx", b"yy", b"ox", b"oy"],
        12 => &[b"xx", b"xy", b"xz", b"yx", b"yy", b"yz", b"zx", b"zy", b"zz"],
        13 => &[b"xx", b"xy", b"xz", b"yx", b"yy", b"yz", b"zx", b"zy", b"zz", b"xo", b"yo", b"zo"],
        14 => &[b"xx", b"xy", b"xz", b"xw", b"yx", b"yy", b"yz", b"yw", b"zx", b"zy", b"zz", b"zw", b"xo", b"yo", b"zo", b"wo"],
        _=>return None,
    };
    names.iter().position(|name|name.len()==field.len() && name.iter().zip(field).all(|(&a,&b)|u32::from(a)==b))
}
unsafe fn assign<T:Copy>(kind:u32,field:*const u32,len:usize,sources:*const *const T,targets:*const *mut T,count:usize){
    if len==0 || field.is_null() || sources.is_null() || targets.is_null(){return;}
    let field=core::slice::from_raw_parts(field,len);
    if let Some(i)=field_index(kind,field){if i<count{let s=*sources.add(i);let t=*targets.add(i);if !s.is_null()&&!t.is_null(){*t=*s;}}}
}
#[no_mangle] pub unsafe extern "C" fn godot_fieldwise_assign_real(kind:u32,field:*const u32,len:usize,sources:*const *const Real,targets:*const *mut Real,count:usize){assign(kind,field,len,sources,targets,count)}
#[no_mangle] pub unsafe extern "C" fn godot_fieldwise_assign_i32(kind:u32,field:*const u32,len:usize,sources:*const *const i32,targets:*const *mut i32,count:usize){assign(kind,field,len,sources,targets,count)}
#[cfg(test)] mod tests {use super::*;#[test] fn unknown(){assert_eq!(field_index(0,&[b'z' as u32]),None);assert_eq!(field_index(0,&[b'y' as u32]),Some(1));}}
