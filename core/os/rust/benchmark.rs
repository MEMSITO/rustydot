//**************************************************************************
//  benchmark.rs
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

use std::{collections::HashMap, ffi::c_void, slice, sync::Mutex};

type Key = (Vec<u32>, Vec<u32>);

#[derive(Default)]
struct Marks {
    starts: HashMap<Key, (u64, Option<usize>)>,
    // Dump in completion order, including after another end for the same key.
    results: Vec<(Key, f64)>,
}

type Benchmarks = Mutex<Marks>;

#[no_mangle]
extern "C" fn godot_os_benchmarks_new() -> *mut Benchmarks {
    Box::into_raw(Box::default())
}

#[no_mangle]
unsafe extern "C" fn godot_os_benchmarks_free(marks: *mut Benchmarks) {
    drop(Box::from_raw(marks));
}

#[no_mangle]
unsafe extern "C" fn godot_os_benchmark_mark(
    marks: &Benchmarks,
    context: *const u32,
    context_len: usize,
    name: *const u32,
    name_len: usize,
    ticks: u64,
    begin: bool,
) -> bool {
    use std::collections::hash_map::Entry;
    let key = (
        slice::from_raw_parts(context, context_len).to_vec(),
        slice::from_raw_parts(name, name_len).to_vec(),
    );
    let mut guard = marks.lock().unwrap();
    let marks = &mut *guard;
    match marks.starts.entry(key) {
        Entry::Vacant(entry) if begin => {
            entry.insert((ticks, None));
            true
        }
        Entry::Occupied(mut entry) if !begin => {
            let (start, index) = *entry.get();
            let elapsed = ticks.wrapping_sub(start) as f64 / 1_000_000.0;
            if let Some(i) = index {
                marks.results[i].1 = elapsed;
            } else {
                entry.get_mut().1 = Some(marks.results.len());
                marks.results.push((entry.key().clone(), elapsed));
            }
            true
        }
        _ => false,
    }
}

type Emit = extern "C" fn(*mut c_void, *const u32, usize, *const u32, usize, f64);

#[no_mangle]
extern "C" fn godot_os_benchmark_results(marks: &Benchmarks, ctx: *mut c_void, emit: Emit) {
    let results = marks.lock().unwrap().results.clone();
    for ((context, name), elapsed) in &results {
        emit(
            ctx,
            context.as_ptr(),
            context.len(),
            name.as_ptr(),
            name.len(),
            *elapsed,
        );
    }
}
