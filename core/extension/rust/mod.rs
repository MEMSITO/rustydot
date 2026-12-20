//**************************************************************************
//  mod.rs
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

mod api;
mod compat;
mod document;
mod header;
mod loader;
mod manager;

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::{LazyLock, RwLock};

// Function pointers are opaque here. Only the extension knows their actual signatures.
type Proc = unsafe extern "C" fn();
static INTERFACE: LazyLock<RwLock<HashMap<Vec<u32>, Proc>>> = LazyLock::new(Default::default);

#[no_mangle]
unsafe extern "C" fn godot_extension_register(
    name: *const u32,
    length: usize,
    function: Option<Proc>,
) -> bool {
    let Some(function) = function else {
        return false;
    };
    let name = std::slice::from_raw_parts(name, length);
    let mut functions = INTERFACE.write().unwrap();
    if functions.contains_key(name) {
        return false;
    }
    functions.insert(name.to_vec(), function);
    true
}

#[no_mangle]
unsafe extern "C" fn godot_extension_lookup(name: *const u32, length: usize) -> Option<Proc> {
    INTERFACE
        .read()
        .unwrap()
        .get(std::slice::from_raw_parts(name, length))
        .copied()
}

#[no_mangle]
extern "C" fn godot_extension_clear() {
    *INTERFACE.write().unwrap() = HashMap::new();
}

#[test]
fn interface_registration() {
    extern "C" fn function() {}
    let mut name = vec![65, 66];
    unsafe {
        assert!(godot_extension_register(name.as_ptr(), 2, Some(function)));
        assert!(!godot_extension_register(name.as_ptr(), 2, Some(function)));
        name[0] = 67;
        assert!(godot_extension_lookup(name.as_ptr(), 2).is_none());
        name[0] = 65;
        assert!(godot_extension_lookup(name.as_ptr(), 2).is_some());
        godot_extension_clear();
        assert!(godot_extension_lookup(name.as_ptr(), 2).is_none());
    }
}
