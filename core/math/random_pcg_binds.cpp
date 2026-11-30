/**************************************************************************/
/*  random_pcg_binds.cpp                                                  */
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

#include "core/math/random_pcg.h"
#include "core/os/os.h"
#include "core/templates/vector.h"

static_assert(sizeof(int) == sizeof(int32_t), "Godot int must match Rust i32");
static_assert(sizeof(pcg32_random_t) == 2 * sizeof(uint64_t), "pcg32_random_t ABI mismatch with Rust Pcg32");

RandomPCG::RandomPCG(uint64_t p_seed, uint64_t p_inc) :
		pcg(),
		current_inc(p_inc) {
	// The Rust side mutates this object in place through a pointer (see random_pcg.rs).
	// The layout must be exactly { pcg32_random_t pcg; uint64_t current_seed; uint64_t current_inc; }.
	// The checks live here because the members are private.
	static_assert(sizeof(RandomPCG) == 32, "RandomPCG ABI mismatch with Rust");
	static_assert(offsetof(RandomPCG, pcg) == 0, "RandomPCG ABI mismatch with Rust");
	static_assert(offsetof(RandomPCG, current_seed) == 16, "RandomPCG ABI mismatch with Rust");
	static_assert(offsetof(RandomPCG, current_inc) == 24, "RandomPCG ABI mismatch with Rust");

	seed(p_seed);
}

// Depends on OS, which is still a C++ singleton, so it remains here.
void RandomPCG::randomize() {
	seed(((uint64_t)OS::get_singleton()->get_unix_time() + OS::get_singleton()->get_ticks_usec()) * pcg.state + PCG_DEFAULT_INC_64);
}

// Depends on Vector and vformat, which are still C++ types, so it remains here.
int64_t RandomPCG::rand_weighted(const Vector<float> &p_weights) {
	ERR_FAIL_COND_V_MSG(p_weights.is_empty(), -1, "Weights array is empty.");
	int64_t weights_size = p_weights.size();
	const float *weights = p_weights.ptr();
	float weights_sum = 0.0;
	for (int64_t i = 0; i < weights_size; ++i) {
		ERR_FAIL_COND_V_MSG(weights[i] < 0.0, -1, vformat("Weight array contains the negative value %f at index %d.", weights[i], i));
		weights_sum += weights[i];
	}

	float remaining_distance = randf() * weights_sum;
	for (int64_t i = 0; i < weights_size; ++i) {
		remaining_distance -= weights[i];
		if (remaining_distance < 0) {
			return i;
		}
	}

	for (int64_t i = weights_size - 1; i >= 0; --i) {
		if (weights[i] > 0) {
			return i;
		}
	}
	return -1;
}

// Implemented in Rust.
double RandomPCG::random(double p_from, double p_to) {
	return godot_random_pcg_random_d(this, p_from, p_to);
}

float RandomPCG::random(float p_from, float p_to) {
	return godot_random_pcg_random_f(this, p_from, p_to);
}

int RandomPCG::random(int p_from, int p_to) {
	return godot_random_pcg_random_i(this, p_from, p_to);
}
