//**************************************************************************
//  math_funcs.rs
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

//! C ABI adapter for the math_funcs module.

use super::*;

#[no_mangle] pub extern "C" fn rustydot_math_step_decimals(step: f64) -> i32 { step_decimals(step) }

#[no_mangle] pub extern "C" fn rustydot_math_range_step_decimals(step: f64) -> i32 { range_step_decimals(step) }

#[no_mangle] pub extern "C" fn rustydot_math_ease(x: f64, c: f64) -> f64 { ease(x, c) }

#[no_mangle] pub extern "C" fn rustydot_math_snapped(value: f64, step: f64) -> f64 { snapped(value, step) }

#[no_mangle] pub extern "C" fn rustydot_math_larger_prime(val: u32) -> u32 { larger_prime(val) }

#[no_mangle]
pub extern "C" fn rustydot_math_angle_difference_f32(from: f32, to: f32) -> f32 {
    f32_math::angle_difference(from, to)
}

#[no_mangle]
pub extern "C" fn rustydot_math_lerp_angle_f32(from: f32, to: f32, weight: f32) -> f32 {
    f32_math::lerp_angle(from, to, weight)
}

#[no_mangle]
pub extern "C" fn rustydot_math_cubic_interpolate_angle_f32(from: f32, to: f32, pre: f32, post: f32, weight: f32) -> f32 {
    f32_math::cubic_interpolate_angle(from, to, pre, post, weight)
}

#[no_mangle]
pub extern "C" fn rustydot_math_cubic_interpolate_angle_in_time_f32(from: f32, to: f32, pre: f32, post: f32, weight: f32, to_t: f32, pre_t: f32, post_t: f32) -> f32 {
    f32_math::cubic_interpolate_angle_in_time(from, to, pre, post, weight, to_t, pre_t, post_t)
}

#[no_mangle]
pub extern "C" fn rustydot_math_angle_difference_f64(from: f64, to: f64) -> f64 {
    f64_math::angle_difference(from, to)
}

#[no_mangle]
pub extern "C" fn rustydot_math_lerp_angle_f64(from: f64, to: f64, weight: f64) -> f64 {
    f64_math::lerp_angle(from, to, weight)
}

#[no_mangle]
pub extern "C" fn rustydot_math_cubic_interpolate_angle_f64(from: f64, to: f64, pre: f64, post: f64, weight: f64) -> f64 {
    f64_math::cubic_interpolate_angle(from, to, pre, post, weight)
}

#[no_mangle]
pub extern "C" fn rustydot_math_cubic_interpolate_angle_in_time_f64(from: f64, to: f64, pre: f64, post: f64, weight: f64, to_t: f64, pre_t: f64, post_t: f64) -> f64 {
    f64_math::cubic_interpolate_angle_in_time(from, to, pre, post, weight, to_t, pre_t, post_t)
}
