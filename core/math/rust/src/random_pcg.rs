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

// Rust implementation of the PCG32 generator and of the RandomPCG class logic.
// The memory layout of `RandomPcg` must stay identical to the C++ class
// RandomPCG: { pcg32_random_t pcg; uint64_t current_seed; uint64_t current_inc; }.

use std::f64::consts::TAU;

const PCG_DEFAULT_MULTIPLIER_64: u64 = 6364136223846793005;

// CMP_EPSILON is a double constant in the C++ code, even for the float overloads.
const CMP_EPSILON: f64 = 0.00001;

/// Layout-compatible with `pcg32_random_t` from thirdparty/misc/pcg.h.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pcg32 {
    pub state: u64,
    pub inc: u64,
}

impl Pcg32 {
    #[inline]
    pub fn random(&mut self) -> u32 {
        let oldstate = self.state;
        self.state = oldstate
            .wrapping_mul(PCG_DEFAULT_MULTIPLIER_64)
            .wrapping_add(self.inc);
        let xorshifted = (((oldstate >> 18) ^ oldstate) >> 27) as u32;
        let rot = (oldstate >> 59) as u32;
        (xorshifted >> rot) | (xorshifted << (rot.wrapping_neg() & 31))
    }

    pub fn srandom(&mut self, initstate: u64, initseq: u64) {
        self.state = 0;
        self.inc = (initseq << 1) | 1;
        self.random();
        self.state = self.state.wrapping_add(initstate);
        self.random();
    }

    // Like the C version, `bound == 0` is a division by zero (the caller must not pass it).
    pub fn boundedrand(&mut self, bound: u32) -> u32 {
        let threshold = bound.wrapping_neg() % bound;
        loop {
            let r = self.random();
            if r >= threshold {
                return r % bound;
            }
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RandomPcg {
    pcg: Pcg32,
    current_seed: u64, // The seed the current generator state started from.
    current_inc: u64,
}

const _: () = assert!(std::mem::size_of::<RandomPcg>() == 32);

impl RandomPcg {
    pub fn new(seed: u64, inc: u64) -> Self {
        let mut rng = Self { pcg: Pcg32::default(), current_seed: 0, current_inc: inc };
        rng.seed(seed);
        rng
    }

    #[inline]
    pub fn seed(&mut self, seed: u64) {
        self.current_seed = seed;
        self.pcg.srandom(self.current_seed, self.current_inc);
    }

    #[inline]
    pub fn rand(&mut self) -> u32 { self.pcg.random() }

    #[inline]
    pub fn rand_bounded(&mut self, bounds: u32) -> u32 { self.pcg.boundedrand(bounds) }

    // Obtaining floating point numbers in [0, 1] range with "good enough" uniformity.
    // These functions sample the output of rand() as the fraction part of an infinite binary number,
    // with some tricks applied to reduce ops and branching:
    // 1. Instead of shifting to the first 1 and connecting random bits, we simply set the MSB and LSB to 1.
    //    Provided that the RNG is actually uniform bit by bit, this should have the exact same effect.
    // 2. In order to compensate for exponent info loss, we count zeros from another random number,
    //    and just add that to the initial offset.
    //    This has the same probability as counting and shifting an actual bit stream: 2^-n for n zeroes.
    // For all numbers above 2^-96 (2^-64 for floats), the functions should be uniform.
    // However, all numbers below that threshold are floored to 0.
    pub fn randd(&mut self) -> f64 {
        let proto_exp_offset = self.rand();
        if proto_exp_offset == 0 {
            return 0.0;
        }
        // The C++ expression `(((uint64_t)rand()) << 32) | rand() | ...` leaves the operand
        // order unspecified; the first call is the high word (left-to-right, as GCC/Clang/MSVC do).
        let hi = self.rand() as u64;
        let lo = self.rand() as u64;
        let significand = (hi << 32) | lo | 0x8000_0000_0000_0001u64;
        // ldexp(x, e) for e in [-95, -64]: multiplication by an exact power of two.
        let e = -64 - proto_exp_offset.leading_zeros() as i32;
        let scale = f64::from_bits(((1023 + e) as u64) << 52);
        (significand as f64) * scale
    }

    pub fn randf(&mut self) -> f32 {
        let proto_exp_offset = self.rand();
        if proto_exp_offset == 0 {
            return 0.0;
        }
        let significand = self.rand() | 0x8000_0001u32;
        // ldexp(x, e) for e in [-63, -32]: multiplication by an exact power of two.
        let e = -32 - proto_exp_offset.leading_zeros() as i32;
        let scale = f32::from_bits(((127 + e) as u32) << 23);
        (significand as f32) * scale
    }

    pub fn randfn_d(&mut self, mean: f64, deviation: f64) -> f64 {
        let mut temp = self.randd();
        if temp < CMP_EPSILON {
            // To prevent generating of INF value in log function, resulting to return NaN value from this function.
            temp += CMP_EPSILON;
        }
        // Box-Muller transform.
        mean + deviation * ((TAU * self.randd()).cos() * (-2.0 * temp.ln()).sqrt())
    }

    // The C++ float overload mixes float and double arithmetic; the same promotions are kept here.
    pub fn randfn_f(&mut self, mean: f32, deviation: f32) -> f32 {
        let mut temp = self.randf();
        if (temp as f64) < CMP_EPSILON {
            temp = ((temp as f64) + CMP_EPSILON) as f32;
        }
        let c = ((TAU as f32) * self.randf()).cos(); // float
        let l = temp.ln(); // float
        let s = (-2.0f64 * (l as f64)).sqrt(); // double
        ((mean as f64) + (deviation as f64) * ((c as f64) * s)) as f32 // Box-Muller transform.
    }

    pub fn random_d(&mut self, from: f64, to: f64) -> f64 {
        self.randd() * (to - from) + from
    }

    pub fn random_f(&mut self, from: f32, to: f32) -> f32 {
        self.randf() * (to - from) + from
    }

    pub fn random_i(&mut self, from: i32, to: i32) -> i32 {
        if from == to {
            return from;
        }

        let min = from.min(to) as i64;
        let max = from.max(to) as i64;
        let diff = (max - min) as u32;

        if diff == u32::MAX {
            // Can't add 1 to max uint32_t value for inclusive range, so call rand without passing bounds.
            return ((self.rand() as i64) + min) as i32;
        }

        ((self.rand_bounded(diff + 1) as i64) + min) as i32
    }
}

// C ABI: the C++ RandomPCG object is passed by pointer and mutated in place.
#[no_mangle] pub unsafe extern "C" fn godot_random_pcg_seed(rng: *mut RandomPcg, seed: u64) { (*rng).seed(seed); }
#[no_mangle] pub unsafe extern "C" fn godot_random_pcg_rand(rng: *mut RandomPcg) -> u32 { (*rng).rand() }
#[no_mangle] pub unsafe extern "C" fn godot_random_pcg_rand_bounded(rng: *mut RandomPcg, bounds: u32) -> u32 { (*rng).rand_bounded(bounds) }
#[no_mangle] pub unsafe extern "C" fn godot_random_pcg_randd(rng: *mut RandomPcg) -> f64 { (*rng).randd() }
#[no_mangle] pub unsafe extern "C" fn godot_random_pcg_randf(rng: *mut RandomPcg) -> f32 { (*rng).randf() }
#[no_mangle] pub unsafe extern "C" fn godot_random_pcg_randfn_d(rng: *mut RandomPcg, mean: f64, deviation: f64) -> f64 { (*rng).randfn_d(mean, deviation) }
#[no_mangle] pub unsafe extern "C" fn godot_random_pcg_randfn_f(rng: *mut RandomPcg, mean: f32, deviation: f32) -> f32 { (*rng).randfn_f(mean, deviation) }
#[no_mangle] pub unsafe extern "C" fn godot_random_pcg_random_d(rng: *mut RandomPcg, from: f64, to: f64) -> f64 { (*rng).random_d(from, to) }
#[no_mangle] pub unsafe extern "C" fn godot_random_pcg_random_f(rng: *mut RandomPcg, from: f32, to: f32) -> f32 { (*rng).random_f(from, to) }
#[no_mangle] pub unsafe extern "C" fn godot_random_pcg_random_i(rng: *mut RandomPcg, from: i32, to: i32) -> i32 { (*rng).random_i(from, to) }
