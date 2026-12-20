/**************************************************************************/
/*  extension_rust.h                                                      */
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

#include <stddef.h>
#include <stdint.h>

using ExtensionProc = void (*)();
extern "C" {
bool godot_extension_register(const char32_t *name, size_t length, ExtensionProc function);
ExtensionProc godot_extension_lookup(const char32_t *name, size_t length);
void godot_extension_clear();
bool godot_extension_current_hash(const char *class_name, const char *method, uint32_t legacy, uint32_t *current);
bool godot_extension_legacy_hashes(const char *class_name, const char *method, void *ctx, bool (*visit)(void *, uint32_t, uint32_t));

bool godot_extension_match_tags(size_t count, size_t best, bool require_more, void *ctx, bool (*matches)(void *, size_t));
bool godot_extension_allowed(size_t includes, size_t excludes, void *ctx, bool (*matches)(void *, bool, size_t));
int32_t godot_extension_version(const int32_t *parts, size_t count, bool maximum, const uint32_t *engine, uint32_t *version);
bool godot_extension_load_levels(int32_t level, int32_t minimum, int32_t scene, bool first, void *ctx, void (*initialize)(void *, int32_t));
void godot_extension_unload_levels(int32_t level, void *ctx, void (*deinitialize)(void *, int32_t));
bool godot_extension_set_level(int32_t *current, int32_t level, bool initialize);
}

struct ExtensionChanges {
	bool (*is_loaded)(void *, size_t);
	bool (*is_requested)(void *, size_t);
	bool (*library_exists)(void *, size_t);
	void (*write_list)(void *);
	void (*remove_list)(void *);
	int32_t (*apply)(void *, bool, size_t);
};
extern "C" {
bool godot_extension_apply_changes(size_t requested, size_t loaded, void *ctx, const ExtensionChanges *callbacks, bool *reload);
bool godot_extension_header(const uint8_t *json, size_t length, void *ctx, void (*write)(void *, const uint8_t *, size_t));
int32_t godot_extension_validate(const uint8_t *old_api, size_t old_len, const uint8_t *new_api, size_t new_len, void (*report)(const uint8_t *, size_t));
}

// Callbacks are synchronous and borrow the manager's Ref<GDExtension>.
struct ExtensionReload {
	bool (*prepare)(void *);
	int32_t (*unload)(void *);
	void (*clear_bindings)(void *);
	void (*close)(void *);
	int32_t (*open)(void *);
	int32_t (*initialize)(void *);
	void (*restore)(void *);
	void (*notify)(void *);
};
extern "C" int32_t godot_extension_reload(void *ctx, const ExtensionReload *callbacks);
