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

// Rust counterparts of the Math:: helpers from core/math/math_funcs.h and
// core/math/math_funcs.cpp. Operation order is kept identical to the C++ originals.


// ----------------------------------------------------------------------------
// Real-typed helpers used by other Rust modules (inline in the C++ header).
// ----------------------------------------------------------------------------

macro_rules! scalar_math {
    ($module:ident, $ty:ty, $tau:expr) => {
        pub mod $module {
            type Scalar = $ty;
            const TAU: Scalar = $tau;
            #[inline]
            pub fn lerp(from: Scalar, to: Scalar, weight: Scalar) -> Scalar {
                from + (to - from) * weight
            }

            #[inline]
            pub fn cubic_interpolate(from: Scalar, to: Scalar, pre: Scalar, post: Scalar, weight: Scalar) -> Scalar {
                0.5 * ((from * 2.0)
                    + (-pre + to) * weight
                    + (2.0 * pre - 5.0 * from + 4.0 * to - post) * (weight * weight)
                    + (-pre + 3.0 * from - 3.0 * to + post) * (weight * weight * weight))
            }

            /// Barry-Goldman method.
            #[inline]
            pub fn cubic_interpolate_in_time(
                from: Scalar,
                to: Scalar,
                pre: Scalar,
                post: Scalar,
                weight: Scalar,
                to_t: Scalar,
                pre_t: Scalar,
                post_t: Scalar,
            ) -> Scalar {
                let t = lerp(0.0, to_t, weight);
                let a1 = lerp(pre, from, if pre_t == 0.0 { 0.0 } else { (t - pre_t) / -pre_t });
                let a2 = lerp(from, to, if to_t == 0.0 { 0.5 } else { t / to_t });
                let a3 = lerp(
                    to,
                    post,
                    if post_t - to_t == 0.0 { 1.0 } else { (t - to_t) / (post_t - to_t) },
                );
                let b1 = lerp(
                    a1,
                    a2,
                    if to_t - pre_t == 0.0 { 0.0 } else { (t - pre_t) / (to_t - pre_t) },
                );
                let b2 = lerp(a2, a3, if post_t == 0.0 { 1.0 } else { t / post_t });
                lerp(b1, b2, if to_t == 0.0 { 0.5 } else { t / to_t })
            }

            #[inline]
            pub fn bezier_interpolate(a: Scalar, b: Scalar, c: Scalar, d: Scalar, t: Scalar) -> Scalar {
                let omt = 1.0 - t;
                let omt2 = omt * omt;
                let omt3 = omt2 * omt;
                let t2 = t * t;
                let t3 = t2 * t;
                a * omt3 + b * omt2 * t * 3.0 + c * omt * t2 * 3.0 + d * t3
            }

            #[inline]
            pub fn bezier_derivative(a: Scalar, b: Scalar, c: Scalar, d: Scalar, t: Scalar) -> Scalar {
                let omt = 1.0 - t;
                let omt2 = omt * omt;
                let t2 = t * t;
                (b - a) * 3.0 * omt2 + (c - b) * 6.0 * omt * t + (d - c) * 3.0 * t2
            }

            #[inline]
            pub fn angle_difference(from: Scalar, to: Scalar) -> Scalar {
                let difference = (to - from) % TAU;
                (2.0 * difference) % TAU - difference
            }

            #[inline]
            pub fn lerp_angle(from: Scalar, to: Scalar, weight: Scalar) -> Scalar {
                from + angle_difference(from, to) * weight
            }

            #[inline]
            fn unwrap_angles(from: Scalar, to: Scalar, pre: Scalar, post: Scalar) -> (Scalar, Scalar, Scalar, Scalar) {
                let from = from % TAU;
                let pre_diff = (pre - from) % TAU;
                let pre = from + (2.0 * pre_diff) % TAU - pre_diff;
                let to_diff = (to - from) % TAU;
                let to = from + (2.0 * to_diff) % TAU - to_diff;
                let post_diff = (post - to) % TAU;
                let post = to + (2.0 * post_diff) % TAU - post_diff;
                (from, to, pre, post)
            }

            pub fn cubic_interpolate_angle(from: Scalar, to: Scalar, pre: Scalar, post: Scalar, t: Scalar) -> Scalar {
                let (from, to, pre, post) = unwrap_angles(from, to, pre, post);
                cubic_interpolate(from, to, pre, post, t)
            }

            pub fn cubic_interpolate_angle_in_time(from: Scalar, to: Scalar, pre: Scalar, post: Scalar, t: Scalar, to_t: Scalar, pre_t: Scalar, post_t: Scalar) -> Scalar {
                let (from, to, pre, post) = unwrap_angles(from, to, pre, post);
                cubic_interpolate_in_time(from, to, pre, post, t, to_t, pre_t, post_t)
            }
        }
    };
}

scalar_math!(f32_math, f32, core::f32::consts::TAU);
scalar_math!(f64_math, f64, core::f64::consts::TAU);

#[cfg(not(feature = "double_precision"))]
pub use f32_math::{lerp, cubic_interpolate, cubic_interpolate_in_time, bezier_interpolate, bezier_derivative, angle_difference, lerp_angle, cubic_interpolate_angle, cubic_interpolate_angle_in_time};
#[cfg(feature = "double_precision")]
pub use f64_math::{lerp, cubic_interpolate, cubic_interpolate_in_time, bezier_interpolate, bezier_derivative, angle_difference, lerp_angle, cubic_interpolate_angle, cubic_interpolate_angle_in_time};

// ----------------------------------------------------------------------------
// Non-inline helpers from math_funcs.cpp (double only, as in the original).
// ----------------------------------------------------------------------------

pub fn step_decimals(step: f64) -> i32 {
    const SD: [f64; 10] = [
        0.9999, // somehow compensate for floating point error
        0.09999,
        0.009999,
        0.0009999,
        0.00009999,
        0.000009999,
        0.0000009999,
        0.00000009999,
        0.000000009999,
        0.0000000009999,
    ];

    let abs = step.abs();
    let decs = abs - (abs as i32) as f64; // Strip away integer part
    for (i, s) in SD.iter().enumerate() {
        if decs >= *s {
            return i as i32;
        }
    }
    0
}

// Only meant for editor usage in float ranges, where a step of 0
// means that decimal digits should not be limited in String::num.
pub fn range_step_decimals(step: f64) -> i32 {
    if step < 0.0000000000001 {
        return 16; // Max value hardcoded in String::num
    }
    step_decimals(step)
}

pub fn ease(mut x: f64, c: f64) -> f64 {
    if x < 0.0 {
        x = 0.0;
    } else if x > 1.0 {
        x = 1.0;
    }
    if c > 0.0 {
        if c < 1.0 {
            1.0 - (1.0 - x).powf(1.0 / c)
        } else {
            x.powf(c)
        }
    } else if c < 0.0 {
        // inout ease
        if x < 0.5 {
            (x * 2.0).powf(-c) * 0.5
        } else {
            (1.0 - (1.0 - (x - 0.5) * 2.0).powf(-c)) * 0.5 + 0.5
        }
    } else {
        0.0 // no ease (raw)
    }
}

pub fn snapped(value: f64, step: f64) -> f64 {
    if step != 0.0 {
        (value / step + 0.5).floor() * step
    } else {
        value
    }
}

const PRIMES: [u32; 29] = [
    5, 13, 23, 47, 97, 193, 389, 769, 1543, 3079, 6151, 12289, 24593, 49157, 98317, 196613,
    393241, 786433, 1572869, 3145739, 6291469, 12582917, 25165843, 50331653, 100663319,
    201326611, 402653189, 805306457, 1610612741,
];

/// Returns 0 when `val` is larger than every entry of the table
/// (the C++ wrapper reports that as an error, like ERR_FAIL_COND_V did).
pub fn larger_prime(val: u32) -> u32 {
    for p in PRIMES.iter() {
        if *p > val {
            return *p;
        }
    }
    0
}

// C ABI: plain scalar arguments, no aggregates.


#[cfg(test)]
mod foundation_tests {
    use super::*;
    #[test]
    fn angular_wrap_and_bezier() {
        let d = f64_math::angle_difference(350.0_f64.to_radians(), 10.0_f64.to_radians());
        assert!((d.to_degrees() - 20.0).abs() < 1e-10);
        assert_eq!(f32_math::bezier_interpolate(0.0, 1.0, 2.0, 3.0, 0.0), 0.0);
        assert_eq!(f64_math::bezier_interpolate(0.0, 1.0, 2.0, 3.0, 1.0), 3.0);
        assert_eq!(f32_math::bezier_derivative(0.0, 1.0, 2.0, 3.0, 0.5), 3.0);
    }
}

#[path = "ffi/math_funcs.rs"]
pub mod ffi;
pub use self::ffi::*;
