/**************************************************************************/
/*  os_rust.h                                                             */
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

#include "core/math/math_defs.h"

#include <cstddef>
#include <cstdint>

struct Rect2;
struct RustOsBenchmarks;

struct RustOsDateTime {
	int64_t year;
	int32_t month, day, hour, minute, second;
};

enum class RustOsIdFormat : int32_t {
	HEX,
	MACH_UUID,
	CODE_VIEW,
};

struct RustOsFeatures {
	bool debug, tools, threads, simulator, armv7a, armv7s;
	bool movie, editor_hint, embedded;
};

extern "C" {
void godot_os_boot_rect(real_t p_w, real_t p_h, real_t p_image_w, real_t p_image_h, Rect2 *r_rect);
uint64_t godot_os_dynamic_delay(int32_t p_idle_usec, int32_t p_max_fps);
uint64_t godot_os_adjust_frame_target(uint64_t p_target, uint64_t p_now, uint64_t p_delay);
size_t godot_os_safe_dir_name(const char32_t *p_input, size_t p_len, bool p_allow_paths, char32_t *r_output);
int32_t godot_os_feature(const char32_t *p_name, size_t p_len, const RustOsFeatures *p_features);
bool godot_os_debug_ids(void *p_context, uint64_t p_len, bool (*p_read)(void *, uint64_t, uint8_t *, size_t), void (*p_emit)(void *, uint64_t, uint32_t, RustOsIdFormat));

RustOsBenchmarks *godot_os_benchmarks_new();
void godot_os_benchmarks_free(RustOsBenchmarks *p_marks);
bool godot_os_benchmark_mark(RustOsBenchmarks *p_marks, const char32_t *p_context, size_t p_context_len, const char32_t *p_name, size_t p_name_len, uint64_t p_ticks, bool p_begin);
void godot_os_benchmark_results(const RustOsBenchmarks *p_marks, void *p_ctx, void (*p_emit)(void *, const char32_t *, size_t, const char32_t *, size_t, double));

RustOsDateTime godot_os_from_unix(int64_t p_seconds);
int64_t godot_os_to_unix(const RustOsDateTime *p_datetime);
int32_t godot_os_weekday(const RustOsDateTime *p_datetime);
int32_t godot_os_month_days(int64_t p_year, int32_t p_month);
int32_t godot_os_parse_datetime(const char32_t *p_input, size_t p_len, int32_t (*p_to_int)(const char32_t *, int32_t), RustOsDateTime *r_datetime);
}
