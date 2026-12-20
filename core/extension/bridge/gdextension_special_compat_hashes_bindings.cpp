/**************************************************************************/
/*  gdextension_special_compat_hashes_bindings.cpp                        */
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

#include "core/extension/gdextension_special_compat_hashes.h"

#ifndef DISABLE_DEPRECATED

#include "core/extension/extension_rust.h"
#include "core/object/class_db.h"
#include "core/variant/variant.h"

bool GDExtensionSpecialCompatHashes::lookup_current_hash(const StringName &p_class, const StringName &p_method, uint32_t p_legacy_hash, uint32_t *r_current_hash) {
	return godot_extension_current_hash(p_class.string().utf8().get_data(), p_method.string().utf8().get_data(), p_legacy_hash, r_current_hash);
}

bool GDExtensionSpecialCompatHashes::get_legacy_hashes(const StringName &p_class, const StringName &p_method, Array &r_hashes, bool p_check_valid) {
	struct Context {
		const StringName &klass;
		const StringName &method;
		Array &hashes;
		bool check;
	} context{ p_class, p_method, r_hashes, p_check_valid };
	return godot_extension_legacy_hashes(p_class.string().utf8().get_data(), p_method.string().utf8().get_data(), &context, [](void *ctx, uint32_t legacy, uint32_t current) {
		Context &data = *static_cast<Context *>(ctx);
		if (data.check && !ClassDB::get_method_with_compatibility(data.klass, data.method, current)) {
			WARN_PRINT(vformat("Compatibility hash %d for %s::%s() mapped to non-existent hash %d in extension/rust/compat.rs.", legacy, data.klass, data.method, current));
			return false;
		}
		data.hashes.push_back(legacy);
		return true;
	});
}

// Rust stores the mappings in static read-only slices.
void GDExtensionSpecialCompatHashes::initialize() {}
void GDExtensionSpecialCompatHashes::finalize() {}

#endif // DISABLE_DEPRECATED
