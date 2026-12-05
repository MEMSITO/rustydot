/**************************************************************************/
/*  string_builder_bindings.cpp                                           */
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

#include "core/string/bridge/string_output.h"
#include "core/string/string_builder.h"

StringBuilder &StringBuilder::append(const String &p_string) {
	if (!p_string.is_empty()) {
		const size_t length = p_string.length();
		ERR_FAIL_COND_V(length > INT32_MAX - 1 - string_length, *this);
		strings.push_back(p_string);
		pieces.push_back({ p_string.ptr(), length, false });
		string_length += length;
	}
	return *this;
}

StringBuilder &StringBuilder::append(const char *p_cstring) {
	const size_t length = strlen(p_cstring);
	ERR_FAIL_COND_V(length > INT32_MAX - 1 - string_length, *this);
	pieces.push_back({ p_cstring, length, true });
	string_length += length;
	return *this;
}

String StringBuilder::as_string() const {
	String result;
	rd_string_join(pieces.ptr(), pieces.size(), nullptr, 0, rd_allocate_string, &result);
	return result;
}
