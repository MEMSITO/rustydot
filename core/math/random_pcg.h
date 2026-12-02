/**************************************************************************/
/*  random_pcg.h                                                          */
/**************************************************************************/
/*                         This file is part of:                          */
/*                             RUSTYDOT ENGINE                            */
/*                        https://godotengine.org                         */
/**************************************************************************/
/* Copyright (c) 2026-present Rustydot Engine contributors                */
/*                                          (see RUSTYDOT_AUTHORS.md)     */
/* Copyright (c) 2014-present Godot Engine contributors (see AUTHORS.md). */
/* Copyright (c) 2007-2014 Juan Linietsky, Ariel Manzur.                  */
/*                                                                        */
/* Permission is hereby granted, free of charge, to any person obtaining  */
/* a copy of this software and associated documentation files (the        */
/* "Software"), to deal in the Software without restriction, including    */
/* without limitation the rights to use, copy, modify, merge, publish,    */
/* distribute, sublicense, and/or sell copies of the Software, and to     */
/* permit persons to whom the Software is furnished to do so, subject to  */
/* the following conditions:                                              */
/*                                                                        */
/* The above copyright notice and this permission notice shall be         */
/* included in all copies or substantial portions of the Software.        */
/*                                                                        */
/* THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,        */
/* EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF     */
/* MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. */
/* IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY   */
/* CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,   */
/* TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE      */
/* SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.                 */
/**************************************************************************/

#pragma once

#include "core/math/math_funcs.h"

// Only the pcg32_random_t type and PCG_DEFAULT_INC_64 are still taken from here;
// the generator itself now lives in random_pcg.rs.
#include <thirdparty/misc/pcg.h>

template <typename T>
class Vector;

class RandomPCG;

// C ABI implemented by the Rust rustydot_math crate (see random_pcg.rs).
// The RandomPCG object itself is passed by pointer and mutated in place, so its
// memory layout must match the Rust `RandomPcg` struct. This is checked by
// static_asserts in random_pcg_binds.cpp.
extern "C" {
void godot_random_pcg_seed(RandomPCG *p_rng, uint64_t p_seed);
uint32_t godot_random_pcg_rand(RandomPCG *p_rng);
uint32_t godot_random_pcg_rand_bounded(RandomPCG *p_rng, uint32_t p_bounds);
double godot_random_pcg_randd(RandomPCG *p_rng);
float godot_random_pcg_randf(RandomPCG *p_rng);
double godot_random_pcg_randfn_d(RandomPCG *p_rng, double p_mean, double p_deviation);
float godot_random_pcg_randfn_f(RandomPCG *p_rng, float p_mean, float p_deviation);
double godot_random_pcg_random_d(RandomPCG *p_rng, double p_from, double p_to);
float godot_random_pcg_random_f(RandomPCG *p_rng, float p_from, float p_to);
int32_t godot_random_pcg_random_i(RandomPCG *p_rng, int32_t p_from, int32_t p_to);
}

class RandomPCG {
	pcg32_random_t pcg;
	uint64_t current_seed = 0; // The seed the current generator state started from.
	[[maybe_unused]] uint64_t current_inc = 0;

public:
	static const uint64_t DEFAULT_SEED = 12047754176567800795U;
	static const uint64_t DEFAULT_INC = PCG_DEFAULT_INC_64;

	RandomPCG(uint64_t p_seed = DEFAULT_SEED, uint64_t p_inc = DEFAULT_INC);

	// Implemented in Rust (see random_pcg.rs).
	_FORCE_INLINE_ void seed(uint64_t p_seed) { godot_random_pcg_seed(this, p_seed); }
	_FORCE_INLINE_ uint64_t get_seed() { return current_seed; }

	_FORCE_INLINE_ void set_state(uint64_t p_state) { pcg.state = p_state; }
	_FORCE_INLINE_ uint64_t get_state() const { return pcg.state; }

	void randomize();
	_FORCE_INLINE_ uint32_t rand() { return godot_random_pcg_rand(this); }
	_FORCE_INLINE_ uint32_t rand(uint32_t p_bounds) { return godot_random_pcg_rand_bounded(this, p_bounds); }

	int64_t rand_weighted(const Vector<float> &p_weights);

	// Floating point numbers in the [0, 1] range with "good enough" uniformity.
	// See the algorithm notes in random_pcg.rs.
	_FORCE_INLINE_ double randd() { return godot_random_pcg_randd(this); }
	_FORCE_INLINE_ float randf() { return godot_random_pcg_randf(this); }

	_FORCE_INLINE_ double randfn(double p_mean, double p_deviation) { return godot_random_pcg_randfn_d(this, p_mean, p_deviation); }
	_FORCE_INLINE_ float randfn(float p_mean, float p_deviation) { return godot_random_pcg_randfn_f(this, p_mean, p_deviation); }

	double random(double p_from, double p_to);
	float random(float p_from, float p_to);
	int random(int p_from, int p_to);
};
