/**************************************************************************/
/*  string_name_bindings.cpp                                              */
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

#include "core/os/mutex.h"
#include "core/os/os.h"
#include "core/string/print_string.h"
#include "core/string/string_name.h"
#include "core/string/string_rust.h"
#include "core/templates/paged_allocator.h"

const StringName StringName::EMPTY;

struct StringName::Table {
	static RdNameTable *index;
	static _Data *head;
	template <typename T>
	static _Data *intern(const T &p_name, uint32_t p_hash, bool p_static);
	static BinaryMutex mutex;
	static PagedAllocator<_Data> allocator;
	static bool configured;
};

RdNameTable *StringName::Table::index = nullptr;
StringName::_Data *StringName::Table::head = nullptr;
BinaryMutex StringName::Table::mutex;
PagedAllocator<StringName::_Data> StringName::Table::allocator;
bool StringName::Table::configured = false;

void StringName::setup() {
	ERR_FAIL_COND(Table::configured);
	Table::index = rd_name_table_new();
	Table::configured = true;
}

void StringName::cleanup() {
	MutexLock lock(Table::mutex);

#ifdef DEBUG_ENABLED
	if (unlikely(debug_stringname)) {
		Vector<_Data *> data;
		for (_Data *d = Table::head; d; d = d->next) {
			data.push_back(d);
		}

		print_line("\nStringName reference ranking (from most to least referenced):\n");

		data.sort_custom<DebugSortReferences>();
		int unreferenced_stringnames = 0;
		int rarely_referenced_stringnames = 0;
		const int data_size = data.size();
		for (int i = 0; i < data_size; i++) {
			print_line(itos(i + 1) + ": " + data[i]->name + " - " + itos(data[i]->debug_references));
			if (data[i]->debug_references == 0) {
				unreferenced_stringnames += 1;
			} else if (data[i]->debug_references < 5) {
				rarely_referenced_stringnames += 1;
			}
		}

		print_line(vformat("\nOut of %d StringNames, %d StringNames were never referenced during this run (0 times) (%.2f%%).", data_size, unreferenced_stringnames, unreferenced_stringnames / float(data_size) * 100));
		print_line(vformat("Out of %d StringNames, %d StringNames were rarely referenced during this run (1-4 times) (%.2f%%).", data_size, rarely_referenced_stringnames, rarely_referenced_stringnames / float(data_size) * 100));
	}
#endif
	int lost_strings = 0;
	while (Table::head) {
		_Data *d = Table::head;
		if (d->static_count.get() != d->refcount.get()) {
			lost_strings++;
			if (OS::get_singleton()->is_stdout_verbose()) {
				print_line(vformat("Orphan StringName: %s (static: %d, total: %d)", d->name, d->static_count.get(), d->refcount.get()));
			}
		}
		rd_name_remove(Table::index, d->hash, d);
		Table::head = d->next;
		if (Table::head) {
			Table::head->prev = nullptr;
		}
		Table::allocator.free(d);
	}
	if (lost_strings) {
		print_verbose(vformat("StringName: %d unclaimed string names at exit.", lost_strings));
	}
	rd_name_table_free(Table::index);
	Table::index = nullptr;
	Table::configured = false;
}

void StringName::unref() {
	if (unlikely(!Table::configured)) {
		// Most likely tearing down. It's possible someone is genuinely
		// misusing StringName, but they'll hopefully know soon enough
		// without us printing because something down the line breaks.
		return;
	}

	if (_data && _data->refcount.unref()) {
		MutexLock lock(Table::mutex);

		if (CoreGlobals::leak_reporting_enabled && _data->static_count.get() > 0) {
			ERR_PRINT("BUG: Unreferenced static string to 0: " + _data->name);
		}
		rd_name_remove(Table::index, _data->hash, _data);
		if (_data->prev) {
			_data->prev->next = _data->next;
		} else {
			Table::head = _data->next;
		}

		if (_data->next) {
			_data->next->prev = _data->prev;
		}
		Table::allocator.free(_data);
	}

	_data = nullptr;
}

uint32_t StringName::get_empty_hash() {
	static uint32_t empty_hash = String::hash("");
	return empty_hash;
}

bool StringName::operator==(const String &p_name) const {
	if (_data) {
		return _data->name == p_name;
	}

	return p_name.is_empty();
}

bool StringName::operator==(const char *p_name) const {
	if (_data) {
		return _data->name == p_name;
	}

	return p_name[0] == 0;
}

bool StringName::operator!=(const String &p_name) const {
	return !(operator==(p_name));
}

bool StringName::operator!=(const char *p_name) const {
	return !(operator==(p_name));
}

char32_t StringName::operator[](int p_index) const {
	if (_data) {
		return _data->name[p_index];
	}

	CRASH_BAD_INDEX(p_index, 0);
	return 0;
}

int StringName::length() const {
	if (_data) {
		return _data->name.length();
	}

	return 0;
}

StringName &StringName::operator=(const StringName &p_name) {
	if (this == &p_name) {
		return *this;
	}

	unref();

	if (p_name._data && p_name._data->refcount.ref()) {
		_data = p_name._data;
	}

	return *this;
}

StringName::StringName(const StringName &p_name) {
	_data = nullptr;

	ERR_FAIL_COND(!Table::configured);

	if (p_name._data && p_name._data->refcount.ref()) {
		_data = p_name._data;
	}
}

template <typename T>
StringName::_Data *StringName::Table::intern(const T &p_name, uint32_t p_hash, bool p_static) {
	MutexLock lock(mutex);
	_Data *entry;
	if constexpr (std::is_same_v<T, String>) {
		entry = static_cast<_Data *>(rd_name_find(index, p_hash, p_name.ptr(), p_name.length()));
	} else {
		entry = static_cast<_Data *>(rd_name_find_bytes(index, p_hash, p_name, strlen(p_name)));
	}
	if (entry && entry->refcount.ref()) {
		if (p_static) {
			entry->static_count.increment();
		}
#ifdef DEBUG_ENABLED
		if (unlikely(debug_stringname)) {
			entry->debug_references++;
		}
#endif
		return entry;
	}
	entry = allocator.alloc();
	entry->name = p_name;
	entry->refcount.init();
	entry->static_count.set(p_static ? 1 : 0);
	entry->hash = p_hash;
#ifdef DEBUG_ENABLED
	if (unlikely(debug_stringname)) {
		entry->refcount.ref();
		entry->static_count.increment();
	}
#endif
	entry->next = head;
	entry->prev = nullptr;
	if (head) {
		head->prev = entry;
	}
	head = entry;
	rd_name_insert(index, p_hash, entry, entry->name.ptr(), entry->name.length());
	return entry;
}

StringName::StringName(const char *p_name, bool p_static) {
	ERR_FAIL_COND(!Table::configured);
	if (p_name && *p_name) {
		_data = Table::intern(p_name, String::hash(p_name), p_static);
	}
}

StringName::StringName(const String &p_name, bool p_static) {
	ERR_FAIL_COND(!Table::configured);
	if (!p_name.is_empty()) {
		_data = Table::intern(p_name, p_name.hash(), p_static);
	}
}

bool operator==(const String &p_name, const StringName &p_string_name) {
	return p_string_name.operator==(p_name);
}
bool operator!=(const String &p_name, const StringName &p_string_name) {
	return p_string_name.operator!=(p_name);
}

bool operator==(const char *p_name, const StringName &p_string_name) {
	return p_string_name.operator==(p_name);
}
bool operator!=(const char *p_name, const StringName &p_string_name) {
	return p_string_name.operator!=(p_name);
}
