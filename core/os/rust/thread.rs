//**************************************************************************
//  thread.rs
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

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

// ID 0 is unassigned and ID 1 is reserved for the main thread.
static NEXT_ID: AtomicU64 = AtomicU64::new(2);
static MAIN_ASSIGNED: AtomicBool = AtomicBool::new(false);

#[no_mangle]
extern "C" fn godot_thread_next_id() -> u64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

#[no_mangle]
extern "C" fn godot_thread_set_main(assigned: bool) -> bool {
    MAIN_ASSIGNED
        .compare_exchange(!assigned, assigned, Ordering::AcqRel, Ordering::Acquire)
        .is_ok()
}

thread_local! {
    static NODE_SAFE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[no_mangle]
extern "C" fn godot_thread_node_safe() -> bool {
    NODE_SAFE.with(std::cell::Cell::get)
}

#[no_mangle]
extern "C" fn godot_thread_set_node_safe(safe: bool) {
    NODE_SAFE.with(|flag| flag.set(safe));
}
