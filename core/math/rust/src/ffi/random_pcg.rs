//**************************************************************************
//  random_pcg.rs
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

//! C ABI adapter for the random_pcg module.

use super::*;

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_random_pcg_seed(rng: *mut RandomPcg, seed: u64) { (*rng).seed(seed); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_random_pcg_rand(rng: *mut RandomPcg) -> u32 { (*rng).rand() }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_random_pcg_rand_bounded(rng: *mut RandomPcg, bounds: u32) -> u32 { (*rng).rand_bounded(bounds) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_random_pcg_randd(rng: *mut RandomPcg) -> f64 { (*rng).randd() }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_random_pcg_randf(rng: *mut RandomPcg) -> f32 { (*rng).randf() }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_random_pcg_randfn_d(rng: *mut RandomPcg, mean: f64, deviation: f64) -> f64 { (*rng).randfn_d(mean, deviation) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_random_pcg_randfn_f(rng: *mut RandomPcg, mean: f32, deviation: f32) -> f32 { (*rng).randfn_f(mean, deviation) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_random_pcg_random_d(rng: *mut RandomPcg, from: f64, to: f64) -> f64 { (*rng).random_d(from, to) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_random_pcg_random_f(rng: *mut RandomPcg, from: f32, to: f32) -> f32 { (*rng).random_f(from, to) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle] pub unsafe extern "C" fn godot_random_pcg_random_i(rng: *mut RandomPcg, from: i32, to: i32) -> i32 { (*rng).random_i(from, to) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_random_pcg_weighted(rng: *mut RandomPcg, weights: *const f32, count: usize) -> i64 {
    if rng.is_null() || weights.is_null() || count == 0 || count > isize::MAX as usize / core::mem::size_of::<f32>() { return -1; }
    let weights = unsafe { core::slice::from_raw_parts(weights, count) };
    unsafe { (&mut *rng).rand_weighted(weights) }
}
