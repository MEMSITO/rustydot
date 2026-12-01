//**************************************************************************
//  disjoint_set.rs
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

//! C ABI. Handles are uniquely owned by the C++ DisjointSet instance.
use super::DisjointSet;

#[no_mangle]
pub extern "C" fn godot_disjoint_set_create() -> *mut DisjointSet {
    Box::into_raw(Box::new(DisjointSet::default()))
}

/// # Safety
/// Handle must be null or returned by create and not previously destroyed.
#[no_mangle]
pub unsafe extern "C" fn godot_disjoint_set_destroy(state: *mut DisjointSet) {
    if !state.is_null() { drop(Box::from_raw(state)); }
}

/// # Safety
/// State must be a live, exclusively borrowed handle.
#[no_mangle]
pub unsafe extern "C" fn godot_disjoint_set_insert(state: *mut DisjointSet) -> usize {
    (*state).insert()
}

/// # Safety
/// State must be a live, exclusively borrowed handle.
#[no_mangle]
pub unsafe extern "C" fn godot_disjoint_set_union(state: *mut DisjointSet, a: usize, b: usize) {
    let _ = (*state).union(a, b);
}

/// # Safety
/// State must be a live, exclusively borrowed handle.
#[no_mangle]
pub unsafe extern "C" fn godot_disjoint_set_find(state: *mut DisjointSet, id: usize) -> usize {
    (*state).find(id).unwrap_or(usize::MAX)
}

/// # Safety
/// State must be live and readable for this call.
#[no_mangle]
pub unsafe extern "C" fn godot_disjoint_set_is_root(state: *const DisjointSet, id: usize) -> bool {
    (*state).is_root(id)
}
