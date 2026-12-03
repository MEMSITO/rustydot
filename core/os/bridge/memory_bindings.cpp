/**************************************************************************/
/*  memory.cpp                                                            */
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

#include "core/os/memory.h"

#include "core/profiling/profiling.h"

#ifdef DEV_ENABLED
#include "core/math/math_funcs_binary.h"
#endif

#include <cstdlib>

// Use the engine's CRT and report allocations to its configured profiler.
struct RustOsAllocator {
	void *(*alloc)(size_t, bool);
	void *(*realloc)(void *, size_t);
	void (*free)(void *);
};

static const RustOsAllocator allocator = {
	[](size_t p_size, bool p_zero) -> void * {
		void *ptr = p_zero ? calloc(1, p_size) : malloc(p_size);
		if (ptr) {
			GodotProfileAlloc(ptr, p_size);
		}
		return ptr;
	},
	[](void *p_ptr, size_t p_size) -> void * {
		GodotProfileFree(p_ptr);
		void *ptr = realloc(p_ptr, p_size);
		if (ptr) {
			GodotProfileAlloc(ptr, p_size);
		}
		return ptr;
	},
	[](void *p_ptr) {
		GodotProfileFree(p_ptr);
		free(p_ptr);
	},
};

extern "C" {
void *godot_memory_aligned_alloc(const RustOsAllocator *, size_t p_bytes, size_t p_alignment);
void *godot_memory_aligned_realloc(const RustOsAllocator *, void *p_memory, size_t p_bytes, size_t p_prev_bytes, size_t p_alignment);
void godot_memory_aligned_free(const RustOsAllocator *, void *p_memory);
void *godot_memory_alloc(const RustOsAllocator *, size_t p_bytes, size_t p_pad, bool p_zero, bool p_track);
void *godot_memory_realloc(const RustOsAllocator *, void *p_memory, size_t p_bytes, size_t p_pad, bool p_track);
void godot_memory_free(const RustOsAllocator *, void *p_memory, size_t p_pad, bool p_track);
uint64_t godot_memory_usage(bool p_peak);
}

#ifdef DEBUG_ENABLED
static constexpr bool track_usage = true;
#else
static constexpr bool track_usage = false;
#endif
static_assert(Memory::SIZE_OFFSET == 0);

void *Memory::alloc_aligned_static(size_t p_bytes, size_t p_alignment) {
	DEV_ASSERT(Math::is_power_of_2(p_alignment));
	return godot_memory_aligned_alloc(&allocator, p_bytes, p_alignment);
}

void *Memory::realloc_aligned_static(void *p_memory, size_t p_bytes, size_t p_prev_bytes, size_t p_alignment) {
	DEV_ASSERT(Math::is_power_of_2(p_alignment));
	return godot_memory_aligned_realloc(&allocator, p_memory, p_bytes, p_prev_bytes, p_alignment);
}

void Memory::free_aligned_static(void *p_memory) {
	godot_memory_aligned_free(&allocator, p_memory);
}

template <bool p_ensure_zero>
void *Memory::alloc_static(size_t p_bytes, bool p_pad_align) {
	void *ptr = godot_memory_alloc(&allocator, p_bytes, (track_usage || p_pad_align) ? DATA_OFFSET : 0, p_ensure_zero, track_usage);
	ERR_FAIL_NULL_V(ptr, nullptr);
	return ptr;
}

template void *Memory::alloc_static<true>(size_t p_bytes, bool p_pad_align);
template void *Memory::alloc_static<false>(size_t p_bytes, bool p_pad_align);

void *Memory::realloc_static(void *p_memory, size_t p_bytes, bool p_pad_align) {
	void *ptr = godot_memory_realloc(&allocator, p_memory, p_bytes, (track_usage || p_pad_align) ? DATA_OFFSET : 0, track_usage);
	ERR_FAIL_COND_V(!ptr && (p_bytes > 0 || !p_memory), nullptr);
	return ptr;
}

void Memory::free_static(void *p_ptr, bool p_pad_align) {
	ERR_FAIL_NULL(p_ptr);
	godot_memory_free(&allocator, p_ptr, (track_usage || p_pad_align) ? DATA_OFFSET : 0, track_usage);
}

uint64_t Memory::get_mem_available() {
	return UINT64_MAX;
}

uint64_t Memory::get_mem_usage() {
	return track_usage ? godot_memory_usage(false) : 0;
}

uint64_t Memory::get_mem_max_usage() {
	return track_usage ? godot_memory_usage(true) : 0;
}

_GlobalNil::_GlobalNil() {
	left = this;
	right = this;
	parent = this;
}

_GlobalNil _GlobalNilClass::_nil;
