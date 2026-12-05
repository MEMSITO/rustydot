/**************************************************************************/
/*  optimized_translation_bindings.cpp                                    */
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

#include "core/object/class_db.h"
#include "core/string/optimized_translation.compat.inc"
#include "core/string/optimized_translation.h"
#include "core/string/string_rust.h"
#include "core/templates/local_vector.h"

extern "C" {
#include <thirdparty/misc/smaz.h>
}

bool OptimizedTranslation::generate(const Ref<Translation> &p_from) {
	// This method compresses a Translation instance.
	// Right now, it doesn't handle context or plurals.
#ifdef TOOLS_ENABLED
	ERR_FAIL_COND_V(p_from.is_null(), false);

	List<StringName> keys;
	{
		List<StringName> raw_keys;
		p_from->get_message_list(&raw_keys);

		for (const StringName &key : raw_keys) {
			const String key_str = key.string();
			int p = key_str.find_char(0x04);
			if (p == -1) {
				keys.push_back(key);
			} else {
				const String &msgctxt = key_str.substr(0, p);
				const String &msgid = key_str.substr(p + 1);
				WARN_PRINT(vformat("OptimizedTranslation does not support context, ignoring message '%s' with context '%s'.", msgid, msgctxt));
			}
		}
	}

	const int size = Math::larger_prime(keys.size());
	LocalVector<CharString> key_storage;
	LocalVector<RdTranslationEntry> entries;
	Vector<uint8_t> new_strings;
	key_storage.reserve(keys.size());
	entries.reserve(keys.size());

	for (const StringName &key : keys) {
		key_storage.push_back(key.string().utf8());
		const CharString src_s = p_from->get_message(key).string().utf8();
		CharString compressed;
		int original_size = src_s.size();
		if (original_size != 0) {
			CharString dst_s;
			ERR_FAIL_COND_V(dst_s.resize_uninitialized(src_s.size()) != OK, false);
			int ret = smaz_compress(src_s.get_data(), src_s.size(), dst_s.ptrw(), src_s.size());
			if (ret >= src_s.size()) {
				compressed = src_s;
			} else {
				ERR_FAIL_COND_V(dst_s.resize_uninitialized(ret) != OK, false);
				compressed = dst_s;
			}
		} else {
			original_size = 1;
			ERR_FAIL_COND_V(compressed.resize_uninitialized(1) != OK, false);
			compressed[0] = 0;
		}

		const int offset = new_strings.size();
		ERR_FAIL_COND_V(compressed.size() > INT32_MAX - offset, false);
		ERR_FAIL_COND_V(new_strings.resize_uninitialized(offset + compressed.size()) != OK, false);
		memcpy(new_strings.ptrw() + offset, compressed.get_data(), compressed.size());
		entries.push_back({ key_storage[key_storage.size() - 1].get_data(), uint32_t(offset), uint32_t(compressed.size()), uint32_t(original_size) });
	}

	Vector<int> new_hash_table;
	Vector<int> new_bucket_table;
	ERR_FAIL_COND_V(new_hash_table.resize_uninitialized(size) != OK, false);
	auto allocate = [](void *p_context, size_t p_words) -> int32_t * {
		Vector<int> &table = *static_cast<Vector<int> *>(p_context);
		ERR_FAIL_COND_V(table.resize_uninitialized(p_words) != OK, nullptr);
		return table.ptrw();
	};
	ERR_FAIL_COND_V(!rd_translation_build_index(entries.ptr(), entries.size(), new_hash_table.ptrw(), size, allocate, &new_bucket_table), false);
	hash_table = std::move(new_hash_table);
	bucket_table = std::move(new_bucket_table);
	strings = std::move(new_strings);
	set_locale(p_from->get_locale());

	return true;
#else
	return false;
#endif
}

bool OptimizedTranslation::_set(const StringName &p_name, const Variant &p_value) {
	String prop_name = p_name.string();
	if (prop_name == "hash_table") {
		hash_table = p_value;
	} else if (prop_name == "bucket_table") {
		bucket_table = p_value;
	} else if (prop_name == "strings") {
		strings = p_value;
	} else if (prop_name == "load_from") {
		generate(p_value);
	} else {
		return false;
	}

	return true;
}

bool OptimizedTranslation::_get(const StringName &p_name, Variant &r_ret) const {
	String prop_name = p_name.string();
	if (prop_name == "hash_table") {
		r_ret = hash_table;
	} else if (prop_name == "bucket_table") {
		r_ret = bucket_table;
	} else if (prop_name == "strings") {
		r_ret = strings;
	} else {
		return false;
	}

	return true;
}

const OptimizedTranslation::Bucket *OptimizedTranslation::_get_bucket(uint32_t p_offset) const {
	const uint64_t bucket_table_size = bucket_table.size();
	ERR_FAIL_COND_V_MSG((uint64_t)p_offset + 2 > bucket_table_size, nullptr, "Invalid bucket offset, corrupt translation.");

	const Bucket *bucket = (const Bucket *)&bucket_table.ptr()[p_offset];
	ERR_FAIL_COND_V_MSG(bucket->size < 0 || (uint64_t)p_offset + 2 + (uint64_t)bucket->size * 4 > bucket_table_size, nullptr, "Invalid bucket size, corrupt translation.");
	return bucket;
}

String OptimizedTranslation::_get_string(const Bucket::Elem &p_elem) const {
	ERR_FAIL_COND_V_MSG((uint64_t)p_elem.str_offset + p_elem.comp_size > (uint64_t)strings.size(), String(), "Invalid string offset, corrupt translation.");
	const char *sptr = (const char *)strings.ptr();

	if (p_elem.comp_size == p_elem.uncomp_size) {
		return String::utf8(&sptr[p_elem.str_offset], p_elem.uncomp_size);
	}

	ERR_FAIL_COND_V_MSG(p_elem.uncomp_size > INT32_MAX, String(), "Invalid string size, corrupt translation.");
	CharString uncomp;
	Error err = uncomp.resize_uninitialized(p_elem.uncomp_size);
	ERR_FAIL_COND_V(err != OK, String());
	int len = smaz_decompress(&sptr[p_elem.str_offset], p_elem.comp_size, uncomp.ptrw(), p_elem.uncomp_size);
	ERR_FAIL_COND_V_MSG(len > (int)p_elem.uncomp_size, String(), "Invalid compressed string, corrupt translation.");
	return String::utf8(uncomp.get_data(), len);
}

StringName OptimizedTranslation::get_message(const StringName &p_src_text, const StringName &p_context) const {
	// p_context passed in is ignore. The use of context is not yet supported in OptimizedTranslation.

	int htsize = hash_table.size();

	if (htsize == 0) {
		return StringName();
	}

	CharString str = p_src_text.string().utf8();
	uint32_t h = rd_translation_hash(0, str.get_data());

	const int *htr = hash_table.ptr();
	const uint32_t *htptr = (const uint32_t *)&htr[0];

	uint32_t p = htptr[h % htsize];

	if (p == 0xFFFFFFFF) {
		return StringName(); //nothing
	}

	const Bucket *bucket = _get_bucket(p);
	if (unlikely(!bucket)) {
		return StringName(); // Helper already prints an error.
	}

	h = rd_translation_hash(bucket->func, str.get_data());

	int idx = -1;

	for (int i = 0; i < bucket->size; i++) {
		if (bucket->elem[i].key == h) {
			idx = i;
			break;
		}
	}

	if (idx == -1) {
		return StringName();
	}

	return _get_string(bucket->elem[idx]);
}

Vector<String> OptimizedTranslation::get_translated_message_list() const {
	Vector<String> msgs;

	const int *htr = hash_table.ptr();
	const uint32_t *htptr = (const uint32_t *)&htr[0];

	for (int i = 0; i < hash_table.size(); i++) {
		uint32_t p = htptr[i];
		if (p != 0xFFFFFFFF) {
			const Bucket *bucket = _get_bucket(p);
			if (unlikely(!bucket)) {
				return Vector<String>(); // Helper already prints an error.
			}
			for (int j = 0; j < bucket->size; j++) {
				msgs.push_back(_get_string(bucket->elem[j]));
			}
		}
	}
	return msgs;
}

StringName OptimizedTranslation::get_plural_message(const StringName &p_src_text, const StringName &p_plural_text, int p_n, const StringName &p_context) const {
	// The use of plurals translation is not yet supported in OptimizedTranslation.
	return get_message(p_src_text, p_context);
}

Vector<String> OptimizedTranslation::_get_message_list() const {
	WARN_PRINT_ONCE("OptimizedTranslation does not store the message texts to be translated.");
	return {};
}

void OptimizedTranslation::get_message_list(List<StringName> *r_messages) const {
	WARN_PRINT_ONCE("OptimizedTranslation does not store the message texts to be translated.");
}

int OptimizedTranslation::get_message_count() const {
	WARN_PRINT_ONCE("OptimizedTranslation does not store the message texts to be translated.");
	return 0;
}

void OptimizedTranslation::_get_property_list(List<PropertyInfo> *p_list) const {
	p_list->push_back(PropertyInfo(Variant::PACKED_INT32_ARRAY, "hash_table", PROPERTY_HINT_NONE, "", PROPERTY_USAGE_NO_EDITOR));
	p_list->push_back(PropertyInfo(Variant::PACKED_INT32_ARRAY, "bucket_table", PROPERTY_HINT_NONE, "", PROPERTY_USAGE_NO_EDITOR));
	p_list->push_back(PropertyInfo(Variant::PACKED_BYTE_ARRAY, "strings", PROPERTY_HINT_NONE, "", PROPERTY_USAGE_NO_EDITOR));
	p_list->push_back(PropertyInfo(Variant::OBJECT, "load_from", PROPERTY_HINT_RESOURCE_TYPE, Translation::get_class_static(), PROPERTY_USAGE_EDITOR));
}

void OptimizedTranslation::_bind_methods() {
	ClassDB::bind_method(D_METHOD("generate", "from"), &OptimizedTranslation::generate);
}
