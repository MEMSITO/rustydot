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

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ffi::{c_char, c_void};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};

#[repr(C)]
struct Name {
    data: *const u32,
    length: usize,
}

#[derive(Default)]
struct Tracy {
    strings: HashMap<Vec<u32>, String>,
    locations: HashMap<Location, usize>,
}

#[derive(Hash, PartialEq, Eq)]
struct Location {
    function: usize,
    file: usize,
    method: usize,
    name: usize,
    line: u32,
    script: bool,
}

impl Tracy {
    // The bridge borrows StringName buffers for this call only. Keep the
    // UTF-8 allocations alive and immutable until all SDK locations are freed.
    unsafe fn intern(&mut self, name: Name) -> usize {
        let text = std::slice::from_raw_parts(name.data, name.length);
        if let Some(s) = self.strings.get(text) {
            return s.as_ptr() as usize;
        }
        let mut s: String = text
            .iter()
            .map(|&c| char::from_u32(c).unwrap_or(char::REPLACEMENT_CHARACTER))
            .collect();
        s.push('\0');
        let ptr = s.as_ptr() as usize;
        self.strings.insert(text.to_vec(), s);
        ptr
    }
}

static TRACY: Mutex<Option<Tracy>> = Mutex::new(None);
type Create = extern "C" fn(*const c_char, *const c_char, *const c_char, u32, u32) -> *mut c_void;

#[no_mangle]
extern "C" fn godot_tracy_init() -> bool {
    let mut table = TRACY.lock().unwrap();
    if table.is_some() {
        return false;
    }
    *table = Some(Tracy::default());
    true
}

#[no_mangle]
unsafe extern "C" fn godot_tracy_location(
    function: *const c_void,
    file: Name,
    method: Name,
    name: Name,
    line: u32,
    script: bool,
    create: Create,
) -> *const c_void {
    let mut table = TRACY.lock().unwrap();
    let Some(table) = table.as_mut() else {
        return std::ptr::null();
    };
    let key = Location {
        function: function as usize,
        file: table.intern(file),
        method: table.intern(method),
        name: table.intern(name),
        line,
        script,
    };
    *table.locations.entry(key).or_insert_with_key(|k| {
        create(
            k.name as _,
            k.method as _,
            k.file as _,
            line,
            if script { 0x478cbf } else { 0 },
        ) as usize
    }) as *const c_void
}

#[no_mangle]
extern "C" fn godot_tracy_cleanup(destroy: extern "C" fn(*mut c_void)) -> bool {
    let Some(table) = TRACY.lock().unwrap().take() else {
        return false;
    };
    for location in table.locations.into_values() {
        destroy(location as _);
    }
    true
}

thread_local! {
    static SYSTEM_CALLS: RefCell<HashSet<usize>> = RefCell::default();
}

// The caller holds a StringName reference for the whole system call.
#[no_mangle]
extern "C" fn godot_perfetto_begin(name: *const c_void, system_call: bool) -> bool {
    SYSTEM_CALLS.with_borrow_mut(|calls| {
        if system_call {
            calls.insert(name as usize);
            true
        } else {
            !calls.remove(&(name as usize))
        }
    })
}

#[no_mangle]
extern "C" fn godot_perfetto_end_system_call(name: *const c_void) {
    SYSTEM_CALLS.with_borrow_mut(|calls| calls.remove(&(name as usize)));
}

#[no_mangle]
extern "C" fn godot_instruments_init() -> bool {
    static INITIALIZED: AtomicBool = AtomicBool::new(false);
    !INITIALIZED.swap(true, Ordering::Relaxed)
}

#[test]
fn perfetto_suppresses_only_the_matching_call_on_this_thread() {
    let name = std::ptr::null();
    assert!(godot_perfetto_begin(name, true));
    assert!(
        std::thread::spawn(|| godot_perfetto_begin(std::ptr::null(), false))
            .join()
            .unwrap()
    );
    assert!(!godot_perfetto_begin(name, false));
    assert!(godot_perfetto_begin(name, false));
    assert!(godot_perfetto_begin(name, true));
    godot_perfetto_end_system_call(name);
    assert!(godot_perfetto_begin(name, false));
}

#[test]
fn tracy_interns_by_content_and_frees_every_location() {
    use std::ffi::CStr;
    use std::sync::atomic::AtomicUsize;
    static FREED: AtomicUsize = AtomicUsize::new(0);
    struct Sample {
        name: *const c_char,
        line: u32,
        color: u32,
    }
    extern "C" fn create(
        name: *const c_char,
        _: *const c_char,
        _: *const c_char,
        line: u32,
        color: u32,
    ) -> *mut c_void {
        Box::into_raw(Box::new(Sample { name, line, color })).cast()
    }
    extern "C" fn destroy(ptr: *mut c_void) {
        drop(unsafe { Box::from_raw(ptr.cast::<Sample>()) });
        FREED.fetch_add(1, Ordering::Relaxed);
    }
    let sample = |line, script| {
        let text: Vec<u32> = "тест".chars().map(u32::from).collect();
        let name = || Name {
            data: text.as_ptr(),
            length: text.len(),
        };
        unsafe {
            godot_tracy_location(
                std::ptr::null(),
                name(),
                name(),
                name(),
                line,
                script,
                create,
            )
        }
    };
    assert!(sample(1, true).is_null());
    assert!(godot_tracy_init());
    assert!(!godot_tracy_init());
    let ptr = sample(1, true);
    assert_eq!(ptr, sample(1, true));
    assert_ne!(ptr, sample(1, false));
    assert_ne!(ptr, sample(2, true));
    let data = unsafe { &*ptr.cast::<Sample>() };
    assert_eq!((data.line, data.color), (1, 0x478cbf));
    assert_eq!(
        unsafe { CStr::from_ptr(data.name) }.to_str().unwrap(),
        "тест"
    );
    assert!(godot_tracy_cleanup(destroy));
    assert_eq!(FREED.load(Ordering::Relaxed), 3);
    assert!(!godot_tracy_cleanup(destroy));
    assert!(sample(1, true).is_null());
}
