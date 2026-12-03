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
extern "C" fn is_current_thread_safe_for_nodes() -> bool {
    NODE_SAFE.with(std::cell::Cell::get)
}

#[no_mangle]
extern "C" fn set_current_thread_safe_for_nodes(safe: bool) {
    NODE_SAFE.with(|flag| flag.set(safe));
}

use std::cell::Cell;
use std::ffi::c_void;
use std::thread::{self, JoinHandle};

thread_local! {
    static CALLER_ID: Cell<u64> = Cell::new(godot_thread_next_id());
}

#[no_mangle]
extern "C" fn godot_thread_caller_id() -> u64 {
    CALLER_ID.with(Cell::get)
}

#[no_mangle]
extern "C" fn godot_thread_make_main() -> bool {
    if godot_thread_caller_id() == 1 {
        return true;
    }
    if !godot_thread_set_main(true) {
        return false;
    }
    CALLER_ID.with(|id| id.set(1));
    true
}

#[no_mangle]
extern "C" fn godot_thread_release_main() -> bool {
    if godot_thread_caller_id() != 1 || !godot_thread_set_main(false) {
        return false;
    }
    CALLER_ID.with(|id| id.set(godot_thread_next_id()));
    true
}

type Callback = extern "C" fn(*mut c_void);
#[repr(C)]
#[derive(Clone, Copy)]
struct Hooks {
    priority: Option<extern "C" fn(i32)>,
    init: Option<extern "C" fn()>,
    enter: extern "C" fn(),
    wrapper: Option<extern "C" fn(Callback, *mut c_void)>,
    exit: extern "C" fn(),
    term: Option<extern "C" fn()>,
}

struct Task {
    callback: Callback,
    data: *mut c_void,
    hooks: Hooks,
}

// Thread::start transfers the callback and its user data to the worker.
// As in the C++ API, the caller keeps user data alive until callback return.
unsafe impl Send for Task {}

impl Task {
    fn run(self, id: u64, priority: i32) {
        CALLER_ID.with(|caller| caller.set(id));
        if let Some(set_priority) = self.hooks.priority {
            set_priority(priority);
        }
        if let Some(init) = self.hooks.init {
            init();
        }
        (self.hooks.enter)();
        match self.hooks.wrapper {
            Some(wrapper) => wrapper(self.callback, self.data),
            None => (self.callback)(self.data),
        }
        (self.hooks.exit)();
        if let Some(term) = self.hooks.term {
            term();
        }
    }
}

#[no_mangle]
extern "C" fn godot_thread_start(
    id: u64,
    priority: i32,
    callback: Callback,
    data: *mut c_void,
    hooks: &Hooks,
    stack_size: usize,
) -> *mut JoinHandle<()> {
    let task = Task {
        callback,
        data,
        hooks: *hooks,
    };
    let mut builder = thread::Builder::new();
    if stack_size != 0 || cfg!(windows) {
        builder = builder.stack_size(stack_size);
    }
    match builder.spawn(move || task.run(id, priority)) {
        Ok(handle) => Box::into_raw(Box::new(handle)),
        Err(_) => std::ptr::null_mut(),
    }
}

// Each handle from start is consumed exactly once. Dropping it detaches
// the running thread, whose Task is owned by the worker itself.
#[no_mangle]
unsafe extern "C" fn godot_thread_finish(handle: *mut JoinHandle<()>, join: bool) {
    let handle = Box::from_raw(handle);
    if join {
        handle.join().expect("engine worker panicked");
    }
}
