/**************************************************************************/
/*  ustring_bindings.cpp                                                  */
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
#include "core/string/string_rust.h"
#include "core/string/ustring.h"

STATIC_ASSERT_INCOMPLETE_TYPE(class, Array);
STATIC_ASSERT_INCOMPLETE_TYPE(class, Dictionary);
STATIC_ASSERT_INCOMPLETE_TYPE(class, Object);

#include "core/crypto/crypto_core.h"
#include "core/io/ip_address.h"
#include "core/math/color.h"
#include "core/math/math_funcs.h"
#include "core/object/object.h"
#include "core/os/os.h"
#include "core/string/print_string.h"
#include "core/string/string_name.h"
#include "core/string/translation_server.h"
#include "core/string/ucaps.h"
#include "core/templates/local_vector.h"
#include "core/variant/variant.h"
#include "core/version_generated.gen.h"

#include <thirdparty/grisu2/grisu2.h>

#include <cstdio>
#include <functional>
#include <string>

#ifdef _MSC_VER
#define _CRT_SECURE_NO_WARNINGS // to disable build-time warning which suggested to use strcpy_s instead strcpy
#endif

#if defined(MINGW_ENABLED) || defined(_MSC_VER)
#define snprintf _snprintf_s
#endif

static const int MAX_DECIMALS = 32;
const String String::EMPTY;

Error String::parse_url(String &r_scheme, String &r_host, int &r_port, String &r_path, String &r_fragment) const {
	// Output arguments can refer to the source string.
	const String source = *this;
	RdUrlParts parts{};
	const bool valid = rd_string_parse_url(source.ptr(), source.length(), &parts);
	r_scheme = source.substr(parts.scheme.start, parts.scheme.length).to_lower();
	r_fragment = source.substr(parts.fragment.start, parts.fragment.length);
	r_path = source.substr(parts.path.start, parts.path.length);
	r_host = source.substr(parts.host.start, parts.host.length).to_lower();
	r_port = 0;
	if (!valid) {
		return ERR_INVALID_PARAMETER;
	}
	if (parts.port.start >= 0) {
		const String port = source.substr(parts.port.start, parts.port.length);
		if (!port.is_valid_int()) {
			return ERR_INVALID_PARAMETER;
		}
		r_port = port.to_int();
		if (r_port < 1 || r_port > 65535) {
			return ERR_INVALID_PARAMETER;
		}
	}
	return OK;
}

static void report_invalid_byte(const void *p_context, size_t, uint32_t p_value) {
	const String *text = static_cast<const String *>(p_context);
	if (p_value == 0) {
		text->print_unicode_error("Unexpected NUL character", true);
	} else {
		text->print_unicode_error(vformat("Invalid ASCII codepoint (%x)", p_value), true);
	}
}

void String::append_latin1(const Span<char> &p_cstr) {
	if (p_cstr.is_empty()) {
		return;
	}
	const int previous = length();
	ERR_FAIL_COND(resize_uninitialized(previous + int64_t(p_cstr.size()) + 1) != OK);
	rd_string_decode_bytes(p_cstr.ptr(), p_cstr.size(), true, ptrw() + previous, report_invalid_byte, this);
}

// An input span may point into this string (including for s += s). Keep its
// original backing storage alive if resizing the destination could move it.
static void retain_utf32_source(const String &p_text, const char32_t *p_source, String &r_owner) {
	const char32_t *start = p_text.ptr();
	const std::less<const char32_t *> before;
	if (start && !before(p_source, start) && before(p_source, start + p_text.size())) {
		r_owner = p_text;
	}
}

Error String::append_utf32(const Span<char32_t> &p_cstr) {
	if (p_cstr.is_empty()) {
		return OK;
	}
	const int previous = length();
	ERR_FAIL_COND_V(p_cstr.size() > uint64_t(INT32_MAX - previous - 1), ERR_OUT_OF_MEMORY);
	String source_owner;
	retain_utf32_source(*this, p_cstr.ptr(), source_owner);
	Error err = resize_uninitialized(previous + int64_t(p_cstr.size()) + 1);
	ERR_FAIL_COND_V(err != OK, err);
	auto report = [](const void *p_context, size_t, uint32_t p_value) {
		const String *text = static_cast<const String *>(p_context);
		if (p_value == 0) {
			text->print_unicode_error("Unexpected NUL character", true);
		} else {
			text->print_unicode_error(vformat(p_value > 0x10ffff ? "Invalid unicode codepoint (%x)" : "Unpaired surrogate (%x)", p_value), true);
		}
	};
	return rd_string_decode_utf32(p_cstr.ptr(), p_cstr.size(), ptrw() + previous, report, this) ? OK : ERR_PARSE_ERROR;
}

void String::append_utf32_unchecked(const Span<char32_t> &p_span) {
	if (unlikely(p_span.size() == 0)) {
		// Nothing to do when empty. Otherwise, calling `memcpy` with a nullptr would be UB.
		return;
	}
	const int prev_length = length();
	ERR_FAIL_COND(p_span.size() > uint64_t(INT32_MAX - prev_length - 1));
	String source_owner;
	retain_utf32_source(*this, p_span.ptr(), source_owner);
	ERR_FAIL_COND(resize_uninitialized(prev_length + p_span.size() + 1) != OK);
	char32_t *dst = ptrw() + prev_length;
	memcpy(dst, p_span.ptr(), p_span.size() * sizeof(char32_t));
	*(dst + p_span.size()) = _null;
}

String String::operator+(const String &p_str) const {
	String res = *this;
	res += p_str;
	return res;
}

String String::operator+(const char *p_str) const {
	String res = *this;
	res += p_str;
	return res;
}

String String::operator+(const wchar_t *p_str) const {
	String res = *this;
	res += p_str;
	return res;
}

String String::operator+(const char32_t *p_str) const {
	String res = *this;
	res += p_str;
	return res;
}

String String::operator+(char32_t p_char) const {
	String res = *this;
	res += p_char;
	return res;
}

String operator+(const char *p_chr, const String &p_str) {
	String tmp = p_chr;
	tmp += p_str;
	return tmp;
}

String operator+(const wchar_t *p_chr, const String &p_str) {
#ifdef WINDOWS_ENABLED
	// wchar_t is 16-bit
	String tmp = String::utf16((const char16_t *)p_chr);
#else
	// wchar_t is 32-bit
	String tmp = (const char32_t *)p_chr;
#endif
	tmp += p_str;
	return tmp;
}

String operator+(char32_t p_chr, const String &p_str) {
	return (String::chr(p_chr) + p_str);
}

String &String::operator+=(const String &p_str) {
	if (is_empty()) {
		*this = p_str;
		return *this;
	}
	append_utf32_unchecked(p_str);
	return *this;
}

String &String::operator+=(const char *p_str) {
	append_latin1(p_str);
	return *this;
}

String &String::operator+=(const wchar_t *p_str) {
#ifdef WINDOWS_ENABLED
	// wchar_t is 16-bit
	*this += String::utf16((const char16_t *)p_str);
#else
	// wchar_t is 32-bit
	*this += String((const char32_t *)p_str);
#endif
	return *this;
}

String &String::operator+=(const char32_t *p_str) {
	append_utf32(Span(p_str, strlen(p_str)));
	return *this;
}

String &String::operator+=(char32_t p_char) {
	append_utf32(Span(&p_char, 1));
	return *this;
}

bool String::operator==(const char *p_str) const {
	// Compare Latin-1 encoded c-string.
	return span() == Span(p_str, strlen(p_str)).reinterpret<uint8_t>();
}

bool String::operator==(const wchar_t *p_str) const {
#ifdef WINDOWS_ENABLED
	// wchar_t is 16-bit, parse as UTF-16
	return *this == String::utf16((const char16_t *)p_str);
#else
	// wchar_t is 32-bit, compare char by char
	return *this == (const char32_t *)p_str;
#endif
}

bool String::operator==(const char32_t *p_str) const {
	// Compare UTF-32 encoded c-string.
	return span() == Span(p_str, strlen(p_str));
}

bool String::operator==(const String &p_str) const {
	return span() == p_str.span();
}

bool String::operator==(const Span<char32_t> &p_str_range) const {
	return span() == p_str_range;
}

bool operator==(const char *p_chr, const String &p_str) {
	return p_str == p_chr;
}

bool operator==(const wchar_t *p_chr, const String &p_str) {
#ifdef WINDOWS_ENABLED
	// wchar_t is 16-bit
	return p_str == String::utf16((const char16_t *)p_chr);
#else
	// wchar_t is 32-bit
	return p_str == (const char32_t *)p_chr;
#endif
}

bool operator!=(const char *p_chr, const String &p_str) {
	return !(p_str == p_chr);
}

bool operator!=(const wchar_t *p_chr, const String &p_str) {
#ifdef WINDOWS_ENABLED
	// wchar_t is 16-bit
	return !(p_str == String::utf16((const char16_t *)p_chr));
#else
	// wchar_t is 32-bit
	return !(p_str == String((const char32_t *)p_chr));
#endif
}

bool String::operator!=(const char *p_str) const {
	return (!(*this == p_str));
}

bool String::operator!=(const wchar_t *p_str) const {
	return (!(*this == p_str));
}

bool String::operator!=(const char32_t *p_str) const {
	return (!(*this == p_str));
}

bool String::operator!=(const String &p_str) const {
	return !((*this == p_str));
}

bool String::operator<=(const String &p_str) const {
	return !(p_str < *this);
}

bool String::operator>(const String &p_str) const {
	return p_str < *this;
}

bool String::operator>=(const String &p_str) const {
	return !(*this < p_str);
}

bool String::operator<(const char *p_str) const {
	if (is_empty() && p_str[0] == 0) {
		return false;
	}
	if (is_empty()) {
		return true;
	}
	return str_compare(get_data(), p_str) < 0;
}

bool String::operator<(const wchar_t *p_str) const {
	if (is_empty() && p_str[0] == 0) {
		return false;
	}
	if (is_empty()) {
		return true;
	}

#ifdef WINDOWS_ENABLED
	// wchar_t is 16-bit
	return str_compare(get_data(), String::utf16((const char16_t *)p_str).get_data()) < 0;
#else
	// wchar_t is 32-bit
	return str_compare(get_data(), (const char32_t *)p_str) < 0;
#endif
}

bool String::operator<(const char32_t *p_str) const {
	if (is_empty() && p_str[0] == 0) {
		return false;
	}
	if (is_empty()) {
		return true;
	}

	return str_compare(get_data(), p_str) < 0;
}

bool String::operator<(const String &p_str) const {
	return operator<(p_str.get_data());
}

signed char String::nocasecmp_to(const String &p_str) const {
	return rd_string_compare(ptr(), length(), p_str.ptr(), p_str.length(), true, false, false);
}

signed char String::casecmp_to(const String &p_str) const {
	return rd_string_compare(ptr(), length(), p_str.ptr(), p_str.length(), false, false, false);
}

signed char String::naturalcasecmp_to(const String &p_str) const {
	return rd_string_compare(ptr(), length(), p_str.ptr(), p_str.length(), false, true, false);
}

signed char String::naturalnocasecmp_to(const String &p_str) const {
	return rd_string_compare(ptr(), length(), p_str.ptr(), p_str.length(), true, true, false);
}

signed char String::filecasecmp_to(const String &p_str) const {
	return rd_string_compare(ptr(), length(), p_str.ptr(), p_str.length(), false, true, true);
}

signed char String::filenocasecmp_to(const String &p_str) const {
	return rd_string_compare(ptr(), length(), p_str.ptr(), p_str.length(), true, true, true);
}

String String::_separate_compound_words() const {
	String result;
	rd_string_separate_words(ptr(), length(), { uppercase_letter, size_t(uppercase_letter_size) }, { lowercase_letter, size_t(lowercase_letter_size) }, rd_allocate_string, &result);
	return result;
}

static String join_case_words(const String &p_words, bool p_upper_first, const String &p_separator) {
	Vector<String> words = p_words.strip_edges().split(" ", false);
	for (int i = p_upper_first ? 0 : 1; i < words.size(); i++) {
		String &word = words.write[i];
		word[0] = _find_upper(word[0]);
	}
	return p_separator.join(words);
}

String String::capitalize() const {
	return join_case_words(_separate_compound_words(), true, " ");
}

String String::to_camel_case() const {
	return join_case_words(_separate_compound_words(), false, String());
}

String String::to_pascal_case() const {
	return join_case_words(_separate_compound_words(), true, String());
}

String String::to_snake_case() const {
	return _separate_compound_words().replace_char(' ', '_');
}

String String::to_kebab_case() const {
	return _separate_compound_words().replace_char(' ', '-');
}

String String::get_with_code_lines() const {
	const Vector<String> lines = split("\n");
	String ret;
	for (int i = 0; i < lines.size(); i++) {
		if (i > 0) {
			ret += "\n";
		}
		ret += vformat("%4d | %s", i + 1, lines[i]);
	}
	return ret;
}

int String::get_slice_count(const String &p_splitter) const {
	return is_empty() || p_splitter.is_empty() ? 0 : 1 + count(p_splitter);
}

int String::get_slice_count(const char *p_splitter) const {
	return is_empty() || !p_splitter || !*p_splitter ? 0 : 1 + count(p_splitter);
}

String String::get_slice(const String &p_splitter, int p_slice) const {
	RdStringRange part{};
	rd_string_slice(ptr(), length(), p_splitter.ptr(), p_splitter.length(), p_slice, &part);
	return substr(part.start, part.length);
}

String String::get_slice(const char *p_splitter, int p_slice) const {
	RdStringRange part{};
	rd_string_slice_bytes(ptr(), length(), p_splitter, p_splitter ? strlen(p_splitter) : 0, p_slice, &part);
	return substr(part.start, part.length);
}

String String::get_slicec(char32_t p_splitter, int p_slice) const {
	if (is_empty()) {
		return String();
	}

	if (p_slice < 0) {
		return String();
	}

	const char32_t *c = ptr();
	int i = 0;
	int prev = 0;
	int count = 0;
	while (true) {
		if (c[i] == 0 || c[i] == p_splitter) {
			if (p_slice == count) {
				return substr(prev, i - prev);
			} else if (c[i] == 0) {
				return String();
			} else {
				count++;
				prev = i + 1;
			}
		}

		i++;
	}
}

struct StringSplitResult {
	const String &source;
	Vector<String> parts;

	static void append(void *p_context, int32_t p_start, int32_t p_length) {
		StringSplitResult &result = *static_cast<StringSplitResult *>(p_context);
		result.parts.push_back(result.source.substr(p_start, p_length));
	}
};

Vector<String> String::split_spaces(int p_maxsplit) const {
	StringSplitResult result{ *this, {} };
	rd_string_split_spaces(ptr(), length(), p_maxsplit, StringSplitResult::append, &result);
	return result.parts;
}

Vector<String> String::split(const String &p_splitter, bool p_allow_empty, int p_maxsplit) const {
	StringSplitResult result{ *this, {} };
	rd_string_split(ptr(), length(), p_splitter.ptr(), p_splitter.length(), p_allow_empty, p_maxsplit, false, StringSplitResult::append, &result);
	return result.parts;
}

Vector<String> String::split(const char *p_splitter, bool p_allow_empty, int p_maxsplit) const {
	StringSplitResult result{ *this, {} };
	rd_string_split_bytes(ptr(), length(), p_splitter, p_splitter ? strlen(p_splitter) : 0, p_allow_empty, p_maxsplit, false, StringSplitResult::append, &result);
	return result.parts;
}

Vector<String> String::rsplit(const String &p_splitter, bool p_allow_empty, int p_maxsplit) const {
	StringSplitResult result{ *this, {} };
	rd_string_split(ptr(), length(), p_splitter.ptr(), p_splitter.length(), p_allow_empty, p_maxsplit, true, StringSplitResult::append, &result);
	result.parts.reverse();
	return result.parts;
}

Vector<String> String::rsplit(const char *p_splitter, bool p_allow_empty, int p_maxsplit) const {
	StringSplitResult result{ *this, {} };
	rd_string_split_bytes(ptr(), length(), p_splitter, p_splitter ? strlen(p_splitter) : 0, p_allow_empty, p_maxsplit, true, StringSplitResult::append, &result);
	result.parts.reverse();
	return result.parts;
}

Vector<double> String::split_floats(const String &p_splitter, bool p_allow_empty) const {
	Vector<double> ret;
	int from = 0;
	int len = length();
	if (len == 0) {
		return ret;
	}

	String buffer = *this;
	while (true) {
		int end = find(p_splitter, from);
		if (end < 0) {
			end = len;
		}
		if (p_allow_empty || (end > from)) {
			buffer[end] = 0;
			ret.push_back(String::to_float(&buffer.get_data()[from]));
			buffer[end] = _cowdata.get(end);
		}

		if (end == len) {
			break;
		}

		from = end + p_splitter.length();
	}

	return ret;
}

Vector<float> String::split_floats_mk(const Vector<String> &p_splitters, bool p_allow_empty) const {
	Vector<float> ret;
	int from = 0;
	int len = length();
	if (len == 0) {
		return ret;
	}

	String buffer = *this;
	while (true) {
		int idx = 0;
		int end = findmk(p_splitters, from, &idx);
		int spl_len = 1;
		if (end < 0) {
			end = len;
		} else {
			spl_len = p_splitters[idx].length();
		}

		if (p_allow_empty || (end > from)) {
			buffer[end] = 0;
			ret.push_back(String::to_float(&buffer.get_data()[from]));
			buffer[end] = _cowdata.get(end);
		}

		if (end == len) {
			break;
		}

		from = end + spl_len;
	}

	return ret;
}

Vector<int> String::split_ints(const String &p_splitter, bool p_allow_empty) const {
	Vector<int> ret;
	int from = 0;
	int len = length();
	if (len == 0) {
		return ret;
	}

	while (true) {
		int end = find(p_splitter, from);
		if (end < 0) {
			end = len;
		}
		if (p_allow_empty || (end > from)) {
			ret.push_back(String::to_int(&get_data()[from], end - from));
		}

		if (end == len) {
			break;
		}

		from = end + p_splitter.length();
	}

	return ret;
}

Vector<int> String::split_ints_mk(const Vector<String> &p_splitters, bool p_allow_empty) const {
	Vector<int> ret;
	int from = 0;
	int len = length();
	if (len == 0) {
		return ret;
	}

	while (true) {
		int idx = 0;
		int end = findmk(p_splitters, from, &idx);
		int spl_len = 1;
		if (end < 0) {
			end = len;
		} else {
			spl_len = p_splitters[idx].length();
		}

		if (p_allow_empty || (end > from)) {
			ret.push_back(String::to_int(&get_data()[from], end - from));
		}

		if (end == len) {
			break;
		}

		from = end + spl_len;
	}

	return ret;
}

String String::join(const Vector<String> &p_parts) const {
	if (p_parts.is_empty()) {
		return String();
	} else if (p_parts.size() == 1) {
		return p_parts[0];
	}

	LocalVector<RdStringPiece> pieces;
	pieces.reserve(p_parts.size());
	for (const String &part : p_parts) {
		pieces.push_back({ part.ptr(), size_t(part.length()), false });
	}

	String result;
	rd_string_join(pieces.ptr(), pieces.size(), ptr(), length(), rd_allocate_string, &result);
	return result;
}

char32_t String::char_uppercase(char32_t p_char) {
	return _find_upper(p_char);
}

char32_t String::char_lowercase(char32_t p_char) {
	return _find_lower(p_char);
}

String String::to_upper() const {
	if (is_empty()) {
		return *this;
	}
	String result;
	ERR_FAIL_COND_V(result.resize_uninitialized(size()) != OK, String());
	rd_string_change_case(ptr(), length(), result.ptrw(), true);
	return result;
}

String String::to_lower() const {
	if (is_empty()) {
		return *this;
	}
	String result;
	ERR_FAIL_COND_V(result.resize_uninitialized(size()) != OK, String());
	rd_string_change_case(ptr(), length(), result.ptrw(), false);
	return result;
}

String String::num(double p_num, int p_decimals) {
	if (Math::is_nan(p_num)) {
		return "nan";
	}

	if (Math::is_inf(p_num)) {
		if (std::signbit(p_num)) {
			return "-inf";
		} else {
			return "inf";
		}
	}

	if (p_decimals < 0) {
		p_decimals = 14;
		const double abs_num = Math::abs(p_num);
		if (abs_num > 10) {
			// We want to align the digits to the above reasonable default, so we only
			// need to subtract log10 for numbers with a positive power of ten.
			p_decimals -= (int)std::floor(std::log10(abs_num));
		}
	}
	if (p_decimals > MAX_DECIMALS) {
		p_decimals = MAX_DECIMALS;
	}

	char fmt[7];
	fmt[0] = '%';
	fmt[1] = '.';

	if (p_decimals < 0) {
		fmt[1] = 'l';
		fmt[2] = 'f';
		fmt[3] = 0;
	} else if (p_decimals < 10) {
		fmt[2] = '0' + p_decimals;
		fmt[3] = 'l';
		fmt[4] = 'f';
		fmt[5] = 0;
	} else {
		fmt[2] = '0' + (p_decimals / 10);
		fmt[3] = '0' + (p_decimals % 10);
		fmt[4] = 'l';
		fmt[5] = 'f';
		fmt[6] = 0;
	}
	// if we want to convert a double with as much decimal places as
	// DBL_MAX or DBL_MIN then we would theoretically need a buffer of at least
	// DBL_MAX_10_EXP + 2 for DBL_MAX and DBL_MAX_10_EXP + 4 for DBL_MIN.
	// BUT those values where still giving me exceptions, so I tested from
	// DBL_MAX_10_EXP + 10 incrementing one by one and DBL_MAX_10_EXP + 17 (325)
	// was the first buffer size not to throw an exception
	char buf[325];

#if defined(__GNUC__) || defined(_MSC_VER)
	// PLEASE NOTE that, albeit vcrt online reference states that snprintf
	// should safely truncate the output to the given buffer size, we have
	// found a case where this is not true, so we should create a buffer
	// as big as needed
	snprintf(buf, 325, fmt, p_num);
#else
	sprintf(buf, fmt, p_num);
#endif

	buf[324] = 0;
	// Destroy trailing zeroes, except one after period.
	{
		bool period = false;
		int z = 0;
		while (buf[z]) {
			if (buf[z] == '.') {
				period = true;
			}
			z++;
		}

		if (period) {
			z--;
			while (z > 0) {
				if (buf[z] == '0') {
					buf[z] = 0;
				} else if (buf[z] == '.') {
					buf[z + 1] = '0';
					break;
				} else {
					break;
				}

				z--;
			}
		}
	}

	return buf;
}

String String::num_int64(int64_t p_num, int p_base, bool p_capitalize_hex) {
	ERR_FAIL_COND_V_MSG(p_base < 2 || p_base > 36, "", "Cannot convert to base " + itos(p_base) + ", since the value is " + (p_base < 2 ? "less than 2." : "greater than 36."));
	String result;
	uint64_t magnitude = p_num < 0 ? 0 - uint64_t(p_num) : uint64_t(p_num);
	rd_string_format_integer(magnitude, p_num < 0, p_base, p_capitalize_hex, rd_allocate_string, &result);
	return result;
}

String String::num_uint64(uint64_t p_num, int p_base, bool p_capitalize_hex) {
	ERR_FAIL_COND_V_MSG(p_base < 2 || p_base > 36, "", "Cannot convert to base " + itos(p_base) + ", since the value is " + (p_base < 2 ? "less than 2." : "greater than 36."));
	String result;
	rd_string_format_integer(p_num, false, p_base, p_capitalize_hex, rd_allocate_string, &result);
	return result;
}

String String::num_real(double p_num, bool p_trailing) {
	if (Math::is_nan(p_num) || Math::is_inf(p_num)) {
		return num(p_num, 0);
	}

	if (p_num == (double)(int64_t)p_num) {
		if (p_trailing) {
			return num_int64((int64_t)p_num) + ".0";
		} else {
			return num_int64((int64_t)p_num);
		}
	}

	int decimals = 14;
	// We want to align the digits to the above sane default, so we only need
	// to subtract log10 for numbers with a positive power of ten magnitude.
	const double abs_num = Math::abs(p_num);
	if (abs_num > 10) {
		decimals -= (int)std::floor(std::log10(abs_num));
	}

	return num(p_num, decimals);
}

String String::num_real(float p_num, bool p_trailing) {
	if (Math::is_nan(p_num) || Math::is_inf(p_num)) {
		return num(p_num, 0);
	}

	if (p_num == (float)(int64_t)p_num) {
		if (p_trailing) {
			return num_int64((int64_t)p_num) + ".0";
		} else {
			return num_int64((int64_t)p_num);
		}
	}
	int decimals = 6;
	// We want to align the digits to the above sane default, so we only need
	// to subtract log10 for numbers with a positive power of ten magnitude.
	const float abs_num = Math::abs(p_num);
	if (abs_num > 10) {
		decimals -= (int)std::floor(std::log10(abs_num));
	}
	return num(p_num, decimals);
}

String String::num_scientific(double p_num) {
	if (Math::is_nan(p_num) || Math::is_inf(p_num)) {
		return num(p_num, 0);
	}
	char buffer[256];
	char *last = grisu2::to_chars(buffer, p_num);
	return String::ascii(Span(buffer, last - buffer));
}

String String::num_scientific(float p_num) {
	if (Math::is_nan(p_num) || Math::is_inf(p_num)) {
		return num(p_num, 0);
	}
	char buffer[256];
	char *last = grisu2::to_chars(buffer, p_num);
	return String::ascii(Span(buffer, last - buffer));
}

String String::md5(const uint8_t *p_md5) {
	return String::hex_encode_buffer(p_md5, 16);
}

String String::hex_encode_buffer(const uint8_t *p_buffer, int p_len) {
	String result;
	ERR_FAIL_COND_V(p_len < 0 || p_len > (INT32_MAX - 1) / 2, result);
	ERR_FAIL_COND_V(result.resize_uninitialized(p_len * 2 + 1) != OK, String());
	rd_string_hex_encode(p_buffer, p_len, result.ptrw());
	return result;
}

Vector<uint8_t> String::hex_decode() const {
	Vector<uint8_t> result;
	ERR_FAIL_COND_V_MSG(length() % 2 != 0, result, "Hexadecimal string of uneven length.");
	ERR_FAIL_COND_V(result.resize_uninitialized(length() / 2) != OK, Vector<uint8_t>());
	int invalid = rd_string_hex_decode(ptr(), length(), result.ptrw());
	ERR_FAIL_COND_V_MSG(invalid >= 0, Vector<uint8_t>(), vformat("Invalid hexadecimal character \"%s\" at index %d.", chr(operator[](invalid)), invalid));
	return result;
}

void String::print_unicode_error(const String &p_message, bool p_critical) const {
	if (p_critical) {
		print_error(vformat(U"Unicode parsing error, some characters were replaced with � (U+FFFD): %s", p_message));
	} else {
		print_error(vformat("Unicode parsing error: %s", p_message));
	}
}

CharString String::ascii(bool p_allow_extended) const {
	CharString result;
	if (is_empty()) {
		return result;
	}
	ERR_FAIL_COND_V(result.resize_uninitialized(size()) != OK, result);
	auto report = [](const void *p_context, size_t, uint32_t p_value) {
		static_cast<const String *>(p_context)->print_unicode_error(vformat("Invalid unicode codepoint (%x), cannot represent as ASCII/Latin-1", p_value));
	};
	rd_string_encode_bytes(ptr(), length(), p_allow_extended, result.ptrw(), report, this);
	return result;
}

Error String::append_ascii(const Span<char> &p_range) {
	if (p_range.is_empty()) {
		return OK;
	}
	const int previous = length();
	Error err = resize_uninitialized(previous + int64_t(p_range.size()) + 1);
	ERR_FAIL_COND_V(err != OK, err);
	return rd_string_decode_bytes(p_range.ptr(), p_range.size(), false, ptrw() + previous, report_invalid_byte, this) ? OK : ERR_INVALID_DATA;
}

Error String::append_utf8(const char *p_utf8, int p_len) {
	if (!p_utf8) {
		return ERR_INVALID_DATA;
	}
	const size_t len = p_len < 0 ? std::char_traits<char>::length(p_utf8) : size_t(p_len);
	const int previous = length();
	ERR_FAIL_COND_V(len > size_t(INT32_MAX - previous - 1), ERR_OUT_OF_MEMORY);
	Error err = resize_uninitialized(previous + len + 1);
	ERR_FAIL_COND_V(err != OK, err);
	bool valid;
	auto report = [](const void *p_context, size_t p_offset, uint32_t p_value) {
		static_cast<const String *>(p_context)->print_unicode_error(vformat("Invalid UTF-8 sequence at offset %d (%x)", p_offset, p_value), true);
	};
	size_t written = rd_string_decode_utf8(p_utf8, len, ptrw() + previous, &valid, report, this);
	resize_uninitialized(previous + written + 1);
	return valid ? OK : ERR_INVALID_DATA;
}

CharString String::utf8(Vector<uint8_t> *r_ch_length_map) const {
	CharString result;
	if (is_empty()) {
		return result;
	}
	uint8_t *widths = nullptr;
	if (r_ch_length_map) {
		ERR_FAIL_COND_V(r_ch_length_map->resize_uninitialized(length()) != OK, result);
		widths = r_ch_length_map->ptrw();
	}
	auto report = [](const void *p_context, size_t p_offset, uint32_t p_value) {
		static_cast<const String *>(p_context)->print_unicode_error(vformat("Invalid codepoint %x at offset %d for UTF-8", p_value, p_offset), p_value > 0x7fffffff);
	};
	size_t len = rd_string_encode_utf8(ptr(), length(), nullptr, widths, report, this);
	ERR_FAIL_COND_V(len >= INT32_MAX || result.resize_uninitialized(len + 1) != OK, CharString());
	rd_string_encode_utf8(ptr(), length(), result.ptrw(), nullptr, nullptr, nullptr);
	return result;
}

Error String::append_utf16(const char16_t *p_utf16, int p_len, bool p_default_little_endian) {
	if (!p_utf16) {
		return ERR_INVALID_DATA;
	}
	const size_t len = p_len < 0 ? std::char_traits<char16_t>::length(p_utf16) : size_t(p_len);
	const int previous = length();
	ERR_FAIL_COND_V(len > size_t(INT32_MAX - previous - 1), ERR_OUT_OF_MEMORY);
	Error err = resize_uninitialized(previous + len + 1);
	ERR_FAIL_COND_V(err != OK, err);
	bool valid;
	auto report = [](const void *p_context, size_t p_offset, uint32_t p_value) {
		static_cast<const String *>(p_context)->print_unicode_error(vformat("Invalid UTF-16 sequence at offset %d (%x)", p_offset, p_value));
	};
	size_t written = rd_string_decode_utf16(p_utf16, len, p_default_little_endian, ptrw() + previous, &valid, report, this);
	if (written == 0) {
		clear();
		return OK;
	}
	resize_uninitialized(previous + written + 1);
	return valid ? OK : ERR_PARSE_ERROR;
}

Char16String String::utf16() const {
	Char16String result;
	if (is_empty()) {
		return result;
	}
	auto report = [](const void *p_context, size_t p_offset, uint32_t p_value) {
		static_cast<const String *>(p_context)->print_unicode_error(vformat("Invalid codepoint %x at offset %d for UTF-16", p_value, p_offset), p_value > 0x10ffff);
	};
	size_t len = rd_string_encode_utf16(ptr(), length(), nullptr, report, this);
	ERR_FAIL_COND_V(len >= INT32_MAX || result.resize_uninitialized(len + 1) != OK, Char16String());
	rd_string_encode_utf16(ptr(), length(), result.ptrw(), nullptr, nullptr);
	return result;
}

int64_t String::hex_to_int() const {
	int32_t invalid;
	bool overflow = false;
	int64_t value = rd_string_parse_radix(ptr(), length(), 16, &invalid, &overflow);
	ERR_FAIL_COND_V_MSG(invalid >= 0, 0, vformat(R"(Invalid hexadecimal notation character "%c" (U+%04X) in string "%s".)", get(invalid), int32_t(get(invalid)), *this));
	ERR_FAIL_COND_V_MSG(overflow, value, "Cannot represent " + *this + " as a 64-bit signed integer, since the value is " + (value > 0 ? "too large." : "too small."));
	return value;
}

int64_t String::bin_to_int() const {
	int32_t invalid;
	bool overflow = false;
	int64_t value = rd_string_parse_radix(ptr(), length(), 2, &invalid, &overflow);
	ERR_FAIL_COND_V_MSG(overflow, value, "Cannot represent " + *this + " as a 64-bit signed integer, since the value is " + (value > 0 ? "too large." : "too small."));
	return value;
}

int64_t String::to_int() const {
	bool overflow = false;
	int64_t value = rd_string_integer32(ptr(), length(), true, &overflow);
	ERR_FAIL_COND_V_MSG(overflow, value, "Cannot represent the value as a 64-bit signed integer.");
	return value;
}

int64_t String::to_int(const char *p_str, int p_len) {
	bool overflow = false;
	size_t len = p_len < 0 ? std::char_traits<char>::length(p_str) : size_t(p_len);
	int64_t value = rd_string_integer8(p_str, len, p_len < 0, &overflow);
	ERR_FAIL_COND_V_MSG(overflow, value, "Cannot represent the value as a 64-bit signed integer.");
	return value;
}

int64_t String::to_int(const wchar_t *p_str, int p_len) {
	bool overflow = false;
	size_t len = p_len < 0 ? std::char_traits<wchar_t>::length(p_str) : size_t(p_len);
	int64_t value = sizeof(wchar_t) == 2 ? rd_string_integer16(p_str, len, p_len < 0, &overflow) : rd_string_integer32(p_str, len, p_len < 0, &overflow);
	ERR_FAIL_COND_V_MSG(overflow, value, "Cannot represent the value as a 64-bit signed integer.");
	return value;
}

bool String::is_numeric() const {
	return rd_string_numeric(ptr(), length());
}

template <typename T>
static double string_to_double(const T *p_str, const T **r_end = nullptr) {
	size_t consumed = 0;
	bool clamped = false;
	double result;
	if constexpr (sizeof(T) == 1) {
		result = rd_string_float8(p_str, &consumed, &clamped);
	} else if constexpr (sizeof(T) == 2) {
		result = rd_string_float16(p_str, &consumed, &clamped);
	} else {
		result = rd_string_float32(p_str, &consumed, &clamped);
	}
	if (r_end) {
		*r_end = p_str + consumed;
	}
	if (clamped) {
		WARN_PRINT("Exponent too high");
	}
	return result;
}

double String::to_float(const char *p_str) {
	return string_to_double(p_str);
}

double String::to_float(const char32_t *p_str, const char32_t **r_end) {
	return string_to_double(p_str, r_end);
}

double String::to_float(const wchar_t *p_str, const wchar_t **r_end) {
	return string_to_double(p_str, r_end);
}

uint32_t String::num_characters(int64_t p_int) {
	int r = 1;
	if (p_int < 0) {
		r += 1;
		if (p_int == INT64_MIN) {
			p_int = INT64_MAX;
		} else {
			p_int = -p_int;
		}
	}
	while (p_int >= 10) {
		p_int /= 10;
		r++;
	}
	return r;
}

int64_t String::to_int(const char32_t *p_str, int p_len, bool p_clamp) {
	bool overflow = false;
	size_t len = p_len < 0 ? std::char_traits<char32_t>::length(p_str) : size_t(p_len);
	int64_t value = rd_string_scan_integer(p_str, len, &overflow);
	ERR_FAIL_COND_V_MSG(overflow && !p_clamp, value, "Cannot represent the value as a 64-bit signed integer.");
	return value;
}

double String::to_float() const {
	return string_to_double(get_data());
}

uint32_t String::hash(const char *p_cstr) {
	return rd_string_hash8(p_cstr, -1);
}

uint32_t String::hash(const char *p_cstr, int p_len) {
	return rd_string_hash8(p_cstr, MAX(p_len, 0));
}

uint32_t String::hash(const wchar_t *p_cstr, int p_len) {
	return sizeof(wchar_t) == 2 ? rd_string_hash16(p_cstr, MAX(p_len, 0)) : rd_string_hash32(p_cstr, MAX(p_len, 0));
}

uint32_t String::hash(const wchar_t *p_cstr) {
	return sizeof(wchar_t) == 2 ? rd_string_hash16(p_cstr, -1) : rd_string_hash32(p_cstr, -1);
}

uint32_t String::hash(const char32_t *p_cstr, int p_len) {
	return rd_string_hash32(p_cstr, MAX(p_len, 0));
}

uint32_t String::hash(const char32_t *p_cstr) {
	return rd_string_hash32(p_cstr, -1);
}

uint32_t String::hash() const {
	return rd_string_hash32(get_data(), -1);
}

uint64_t String::hash64() const {
	return rd_string_hash64(get_data());
}

String String::md5_text() const {
	CharString cs = utf8();
	unsigned char hash[16];
	CryptoCore::md5((unsigned char *)cs.ptr(), cs.length(), hash);
	return String::hex_encode_buffer(hash, 16);
}

String String::sha1_text() const {
	CharString cs = utf8();
	unsigned char hash[20];
	CryptoCore::sha1((unsigned char *)cs.ptr(), cs.length(), hash);
	return String::hex_encode_buffer(hash, 20);
}

String String::sha256_text() const {
	CharString cs = utf8();
	unsigned char hash[32];
	CryptoCore::sha256((unsigned char *)cs.ptr(), cs.length(), hash);
	return String::hex_encode_buffer(hash, 32);
}

Vector<uint8_t> String::md5_buffer() const {
	CharString cs = utf8();
	unsigned char hash[16];
	CryptoCore::md5((unsigned char *)cs.ptr(), cs.length(), hash);

	Vector<uint8_t> ret;
	ret.resize_uninitialized(16);
	uint8_t *ret_ptrw = ret.ptrw();
	for (int i = 0; i < 16; i++) {
		ret_ptrw[i] = hash[i];
	}
	return ret;
}

Vector<uint8_t> String::sha1_buffer() const {
	CharString cs = utf8();
	unsigned char hash[20];
	CryptoCore::sha1((unsigned char *)cs.ptr(), cs.length(), hash);

	Vector<uint8_t> ret;
	ret.resize_uninitialized(20);
	uint8_t *ret_ptrw = ret.ptrw();
	for (int i = 0; i < 20; i++) {
		ret_ptrw[i] = hash[i];
	}

	return ret;
}

Vector<uint8_t> String::sha256_buffer() const {
	CharString cs = utf8();
	unsigned char hash[32];
	CryptoCore::sha256((unsigned char *)cs.ptr(), cs.length(), hash);

	Vector<uint8_t> ret;
	ret.resize_uninitialized(32);
	uint8_t *ret_ptrw = ret.ptrw();
	for (int i = 0; i < 32; i++) {
		ret_ptrw[i] = hash[i];
	}
	return ret;
}

String String::insert(int p_at_pos, const String &p_string) const {
	if (p_string.is_empty() || p_at_pos < 0) {
		return *this;
	}

	if (p_at_pos > length()) {
		p_at_pos = length();
	}

	String ret;
	ret.resize_uninitialized(length() + p_string.length() + 1);
	char32_t *ret_ptrw = ret.ptrw();
	const char32_t *this_ptr = ptr();

	if (p_at_pos > 0) {
		memcpy(ret_ptrw, this_ptr, p_at_pos * sizeof(char32_t));
		ret_ptrw += p_at_pos;
	}

	memcpy(ret_ptrw, p_string.ptr(), p_string.length() * sizeof(char32_t));
	ret_ptrw += p_string.length();

	if (p_at_pos < length()) {
		memcpy(ret_ptrw, this_ptr + p_at_pos, (length() - p_at_pos) * sizeof(char32_t));
		ret_ptrw += length() - p_at_pos;
	}

	*ret_ptrw = 0;

	return ret;
}

String String::erase(int p_pos, int p_chars) const {
	ERR_FAIL_COND_V_MSG(p_pos < 0, "", vformat("Invalid starting position for `String.erase()`: %d. Starting position must be positive or zero.", p_pos));
	ERR_FAIL_COND_V_MSG(p_chars < 0, "", vformat("Invalid character count for `String.erase()`: %d. Character count must be positive or zero.", p_chars));
	return left(p_pos) + substr(p_pos + p_chars);
}

String String::remove_char(char32_t p_char) const {
	String result;
	bool changed = rd_string_replace_chars(ptr(), length(), &p_char, 1, 0, rd_allocate_string, &result);
	return changed ? result : *this;
}

String String::remove_chars(const String &p_chars) const {
	String result;
	bool changed = rd_string_replace_chars(ptr(), length(), p_chars.ptr(), p_chars.length(), 0, rd_allocate_string, &result);
	return changed ? result : *this;
}

String String::remove_chars(const char *p_chars) const {
	String result;
	bool changed = rd_string_replace_chars_bytes(ptr(), length(), p_chars, strlen(p_chars), 0, rd_allocate_string, &result);
	return changed ? result : *this;
}

String String::substr(int p_from, int p_chars) const {
	if (p_chars == -1) {
		p_chars = length() - p_from;
	}

	if (is_empty() || p_from < 0 || p_from >= length() || p_chars <= 0) {
		return "";
	}

	if ((p_from + p_chars) > length()) {
		p_chars = length() - p_from;
	}

	if (p_from == 0 && p_chars >= length()) {
		return String(*this);
	}

	String s;
	s.append_utf32_unchecked(Span(ptr() + p_from, p_chars));
	return s;
}

int String::find(const String &p_str, int p_from) const {
	return rd_string_find(ptr(), length(), p_str.ptr(), p_str.length(), p_from, false, false);
}

int String::find(const char *p_str, int p_from) const {
	return rd_string_find_bytes(ptr(), length(), p_str, strlen(p_str), p_from, false, false);
}

int String::find_char(char32_t p_char, int p_from) const {
	return rd_string_find(ptr(), length(), &p_char, 1, p_from, false, false);
}

int String::findmk(const Vector<String> &p_keys, int p_from, int *r_key) const {
	if (p_from < 0) {
		return -1;
	}
	if (p_keys.is_empty()) {
		return -1;
	}

	//int str_len=p_str.length();
	const String *keys = &p_keys[0];
	int key_count = p_keys.size();
	int len = length();

	if (len == 0) {
		return -1; // won't find anything!
	}

	const char32_t *src = get_data();

	for (int i = p_from; i < len; i++) {
		for (int k = 0; k < key_count; k++) {
			const int str_len = keys[k].length();

			if (i + str_len > len) {
				continue; // Can't find this key here.
			}

			const char32_t *str = keys[k].get_data();
			if (are_spans_equal(src + i, str, str_len)) {
				if (r_key) {
					*r_key = k;
				}
				return i;
			}
		}
	}

	return -1;
}

int String::findn(const String &p_str, int p_from) const {
	return rd_string_find(ptr(), length(), p_str.ptr(), p_str.length(), p_from, false, true);
}

int String::findn(const char *p_str, int p_from) const {
	return rd_string_find_bytes(ptr(), length(), p_str, strlen(p_str), p_from, false, true);
}

int String::rfind(const String &p_str, int p_from) const {
	return rd_string_find(ptr(), length(), p_str.ptr(), p_str.length(), p_from, true, false);
}

int String::rfind(const char *p_str, int p_from) const {
	return rd_string_find_bytes(ptr(), length(), p_str, strlen(p_str), p_from, true, false);
}

int String::rfind_char(char32_t p_char, int p_from) const {
	return rd_string_find(ptr(), length(), &p_char, 1, p_from, true, false);
}

int String::rfindn(const String &p_str, int p_from) const {
	return rd_string_find(ptr(), length(), p_str.ptr(), p_str.length(), p_from, true, true);
}

int String::rfindn(const char *p_str, int p_from) const {
	return rd_string_find_bytes(ptr(), length(), p_str, strlen(p_str), p_from, true, true);
}

bool String::ends_with(const String &p_string) const {
	const int l = p_string.length();
	if (l > length()) {
		return false;
	}
	if (l == 0) {
		return true;
	}

	return memcmp(ptr() + (length() - l), p_string.ptr(), l * sizeof(char32_t)) == 0;
}

bool String::ends_with(const char *p_string) const {
	if (!p_string) {
		return false;
	}

	int l = strlen(p_string);
	if (l > length()) {
		return false;
	}

	if (l == 0) {
		return true;
	}

	const char32_t *s = &operator[](length() - l);

	for (int i = 0; i < l; i++) {
		if (static_cast<char32_t>(p_string[i]) != s[i]) {
			return false;
		}
	}

	return true;
}

bool String::begins_with(const String &p_string) const {
	const int l = p_string.length();
	if (l > length()) {
		return false;
	}
	if (l == 0) {
		return true;
	}

	return memcmp(ptr(), p_string.ptr(), l * sizeof(char32_t)) == 0;
}

bool String::begins_with(const char *p_string) const {
	if (!p_string) {
		return false;
	}

	int l = length();
	if (l == 0) {
		return *p_string == 0;
	}

	const char32_t *str = &operator[](0);
	int i = 0;

	while (*p_string && i < l) {
		if ((char32_t)*p_string != str[i]) {
			return false;
		}
		i++;
		p_string++;
	}

	return *p_string == 0;
}

bool String::is_enclosed_in(const String &p_string) const {
	return begins_with(p_string) && ends_with(p_string);
}

bool String::is_subsequence_of(const String &p_string) const {
	return _base_is_subsequence_of(p_string, false);
}

bool String::is_subsequence_ofn(const String &p_string) const {
	return _base_is_subsequence_of(p_string, true);
}

bool String::is_quoted() const {
	return is_enclosed_in("\"") || is_enclosed_in("'");
}

bool String::is_lowercase() const {
	for (const char32_t *str = &operator[](0); *str; str++) {
		if (is_unicode_upper_case(*str)) {
			return false;
		}
	}
	return true;
}

int String::_count(const String &p_string, int p_from, int p_to, bool p_case_insensitive) const {
	return rd_string_count(ptr(), length(), p_string.ptr(), p_string.length(), p_from, p_to, p_case_insensitive);
}

int String::_count(const char *p_string, int p_from, int p_to, bool p_case_insensitive) const {
	return rd_string_count_bytes(ptr(), length(), p_string, strlen(p_string), p_from, p_to, p_case_insensitive);
}

int String::count(const String &p_string, int p_from, int p_to) const {
	return _count(p_string, p_from, p_to, false);
}

int String::count(const char *p_string, int p_from, int p_to) const {
	return _count(p_string, p_from, p_to, false);
}

int String::countn(const String &p_string, int p_from, int p_to) const {
	return _count(p_string, p_from, p_to, true);
}

int String::countn(const char *p_string, int p_from, int p_to) const {
	return _count(p_string, p_from, p_to, true);
}

bool String::_base_is_subsequence_of(const String &p_string, bool p_case_insensitive) const {
	return rd_string_subsequence(ptr(), length(), p_string.ptr(), p_string.length(), p_case_insensitive);
}

Vector<String> String::bigrams() const {
	int n_pairs = length() - 1;
	Vector<String> b;
	if (n_pairs <= 0) {
		return b;
	}
	b.resize_initialized(n_pairs);
	String *b_ptrw = b.ptrw();
	for (int i = 0; i < n_pairs; i++) {
		b_ptrw[i] = substr(i, 2);
	}
	return b;
}

// Similarity according to Sorensen-Dice coefficient
float String::similarity(const String &p_string) const {
	return rd_string_similarity(ptr(), length(), p_string.ptr(), p_string.length());
}

bool String::match(const String &p_wildcard) const {
	return rd_string_match(ptr(), length(), p_wildcard.ptr(), p_wildcard.length(), false);
}

bool String::matchn(const String &p_wildcard) const {
	return rd_string_match(ptr(), length(), p_wildcard.ptr(), p_wildcard.length(), true);
}

static String _replace_common(const String &p_this, const String &p_key, const String &p_with, bool p_case_insensitive, int p_from = 0, bool p_first = false);
static String _replace_common(const String &p_this, const char *p_key, const char *p_with, bool p_case_insensitive, int p_from = 0, bool p_first = false);

String String::format(const Variant &p_values, const String &p_placeholder) const {
	String new_string = *this;

	if (p_values.get_type() == Variant::ARRAY) {
		Array values_arr = p_values;

		for (int i = 0; i < values_arr.size(); i++) {
#ifndef DISABLE_DEPRECATED
			if (values_arr[i].get_type() == Variant::ARRAY) { // Array in Array structure [["name","RobotGuy"], [0,"godot"], ["strength",9000.91]].
				Array value_arr = values_arr[i];

				WARN_DEPRECATED_MSG("In String.format(), Arrays inside another Array are treated as key-value pairs. This behavior is deprecated. Consider using a Dictionary instead.");
				if (value_arr.size() == 2) {
					String key = value_arr[0];
					String val = value_arr[1];

					new_string = new_string.replace(p_placeholder.replace("_", key), val);
				} else {
					ERR_PRINT(vformat("Invalid format: the inner Array at index %d needs to contain only 2 elements, as a key-value pair.", i).ascii().get_data());
				}
				continue;
			}
#endif // DISABLE_DEPRECATED

			// Array structure ["RobotGuy", "Logis", "rookie"].
			String val = values_arr[i];

			if (p_placeholder.contains_char('_')) {
				new_string = new_string.replace(p_placeholder.replace("_", String::num_int64(i)), val);
			} else {
				new_string = new_string.replace_first(p_placeholder, val);
			}
		}
	} else if (p_values.get_type() == Variant::DICTIONARY) {
		Dictionary d = p_values;

		for (const KeyValue<Variant, Variant> &kv : d) {
			new_string = new_string.replace(p_placeholder.replace("_", kv.key), kv.value);
		}
	} else if (p_values.get_type() == Variant::OBJECT) {
		Object *obj = p_values.get_validated_object();
		ERR_FAIL_NULL_V(obj, new_string);

		List<PropertyInfo> props;
		obj->get_property_list(&props);

		for (const PropertyInfo &E : props) {
			String placeholder = p_placeholder.replace("_", E.name);
			int pos = new_string.find(placeholder);
			if (pos != -1) {
				new_string = _replace_common(new_string, placeholder, obj->get(E.name), false, pos);
			}
		}
	} else {
		ERR_PRINT(String("Invalid type: use Array, Dictionary or Object.").ascii().get_data());
	}

	return new_string;
}

static String _replace_common(const String &p_this, const String &p_key, const String &p_with, bool p_case_insensitive, int p_from, bool p_first) {
	String result;
	bool changed = rd_string_replace(p_this.ptr(), p_this.length(), p_key.ptr(), p_key.length(), p_with.ptr(), p_with.length(),
			p_from, p_case_insensitive, p_first, rd_allocate_string, &result);
	return changed ? result : p_this;
}

static String _replace_common(const String &p_this, const char *p_key, const char *p_with, bool p_case_insensitive, int p_from, bool p_first) {
	String result;
	bool changed = rd_string_replace_bytes(p_this.ptr(), p_this.length(), p_key, strlen(p_key), p_with, strlen(p_with),
			p_from, p_case_insensitive, p_first, rd_allocate_string, &result);
	return changed ? result : p_this;
}

String String::replace(const String &p_key, const String &p_with) const {
	return _replace_common(*this, p_key, p_with, false);
}

String String::replace(const char *p_key, const char *p_with) const {
	return _replace_common(*this, p_key, p_with, false);
}

String String::replace_first(const String &p_key, const String &p_with) const {
	return _replace_common(*this, p_key, p_with, false, 0, true);
}

String String::replace_first(const char *p_key, const char *p_with) const {
	return _replace_common(*this, p_key, p_with, false, 0, true);
}

String String::replace_char(char32_t p_key, char32_t p_with) const {
	ERR_FAIL_COND_V_MSG(p_with == 0, *this, "`with` must not be the NUL character.");
	String result;
	bool changed = rd_string_replace_chars(ptr(), length(), &p_key, 1, p_with, rd_allocate_string, &result);
	return changed ? result : *this;
}

String String::replace_chars(const String &p_keys, char32_t p_with) const {
	ERR_FAIL_COND_V_MSG(p_with == 0, *this, "`with` must not be the NUL character.");
	String result;
	bool changed = rd_string_replace_chars(ptr(), length(), p_keys.ptr(), p_keys.length(), p_with, rd_allocate_string, &result);
	return changed ? result : *this;
}

String String::replace_chars(const char *p_keys, char32_t p_with) const {
	ERR_FAIL_COND_V_MSG(p_with == 0, *this, "`with` must not be the NUL character.");
	String result;
	bool changed = rd_string_replace_chars_bytes(ptr(), length(), p_keys, strlen(p_keys), p_with, rd_allocate_string, &result);
	return changed ? result : *this;
}

String String::replacen(const String &p_key, const String &p_with) const {
	return _replace_common(*this, p_key, p_with, true);
}

String String::replacen(const char *p_key, const char *p_with) const {
	return _replace_common(*this, p_key, p_with, true);
}

String String::repeat(int p_count) const {
	ERR_FAIL_COND_V_MSG(p_count < 0, String(), "Parameter count should be a positive number.");
	if (p_count == 1) {
		return *this;
	}
	String result;
	rd_string_repeat(ptr(), length(), p_count, rd_allocate_string, &result);
	return result;
}

String String::reverse() const {
	if (length() <= 1) {
		return *this;
	}
	String result;
	ERR_FAIL_COND_V(result.resize_uninitialized(size()) != OK, String());
	rd_string_reverse(ptr(), length(), result.ptrw());
	return result;
}

String String::left(int p_len) const {
	if (p_len < 0) {
		p_len = length() + p_len;
	}

	if (p_len <= 0) {
		return "";
	}

	if (p_len >= length()) {
		return *this;
	}

	String s;
	s.append_utf32_unchecked(Span(ptr(), p_len));
	return s;
}

String String::right(int p_len) const {
	if (p_len < 0) {
		p_len = length() + p_len;
	}

	if (p_len <= 0) {
		return "";
	}

	if (p_len >= length()) {
		return *this;
	}

	String s;
	s.append_utf32_unchecked(Span(ptr() + length() - p_len, p_len));
	return s;
}

char32_t String::unicode_at(int p_idx) const {
	ERR_FAIL_INDEX_V(p_idx, length(), 0);
	return operator[](p_idx);
}

String String::indent(const String &p_prefix) const {
	String result;
	rd_string_indent(ptr(), length(), p_prefix.ptr(), p_prefix.length(), rd_allocate_string, &result);
	return result;
}

String String::dedent() const {
	String result;
	rd_string_dedent(ptr(), length(), rd_allocate_string, &result);
	return result;
}

String String::strip_edges(bool p_left, bool p_right) const {
	RdStringRange part{};
	rd_string_strip_edges(ptr(), length(), p_left, p_right, &part);
	return substr(part.start, part.length);
}

String String::strip_escapes() const {
	String result;
	rd_string_strip_escapes(ptr(), length(), rd_allocate_string, &result);
	return result;
}

String String::lstrip(const String &p_chars) const {
	RdStringRange part{};
	rd_string_strip_chars(ptr(), length(), p_chars.ptr(), p_chars.length(), true, &part);
	return substr(part.start, part.length);
}

String String::rstrip(const String &p_chars) const {
	RdStringRange part{};
	rd_string_strip_chars(ptr(), length(), p_chars.ptr(), p_chars.length(), false, &part);
	return substr(part.start, part.length);
}

bool String::is_network_share_path() const {
	return begins_with("//") || begins_with("\\\\");
}

String String::simplify_path() const {
	String result;
	rd_string_simplify_path(ptr(), length(), rd_allocate_string, &result);
	return result;
}

static int _humanize_digits(int p_num) {
	if (p_num < 100) {
		return 2;
	} else if (p_num < 1024) {
		return 1;
	} else {
		return 0;
	}
}

String String::humanize_size(uint64_t p_size) {
	int magnitude = 0;
	uint64_t _div = 1;
	while (p_size > _div * 1024 && magnitude < 6) {
		_div *= 1024;
		magnitude++;
	}

	if (magnitude == 0) {
		return String::num_uint64(p_size) + " " + RTR("B");
	} else {
		String suffix;
		switch (magnitude) {
			case 1:
				suffix = RTR("KiB");
				break;
			case 2:
				suffix = RTR("MiB");
				break;
			case 3:
				suffix = RTR("GiB");
				break;
			case 4:
				suffix = RTR("TiB");
				break;
			case 5:
				suffix = RTR("PiB");
				break;
			case 6:
				suffix = RTR("EiB");
				break;
		}

		const double divisor = _div;
		const int digits = _humanize_digits(p_size / _div);
		return String::num(p_size / divisor).pad_decimals(digits) + " " + suffix;
	}
}

bool String::is_absolute_path() const {
	return rd_string_absolute_path(ptr(), length());
}

String String::validate_ascii_identifier() const {
	String result;
	rd_string_validate_identifier(ptr(), length(), {}, {}, rd_allocate_string, &result);
	return result;
}

String String::validate_unicode_identifier() const {
	String result;
	rd_string_validate_identifier(ptr(), length(), { xid_start, size_t(xid_start_size) }, { xid_continue, size_t(xid_continue_size) }, rd_allocate_string, &result);
	return result;
}

bool String::is_valid_ascii_identifier() const {
	return rd_string_valid_identifier(ptr(), length(), {}, {});
}

bool String::is_valid_unicode_identifier() const {
	return rd_string_valid_identifier(ptr(), length(), { xid_start, size_t(xid_start_size) }, { xid_continue, size_t(xid_continue_size) });
}

bool String::is_valid_string() const {
	return rd_string_valid_unicode(ptr(), length());
}

String String::uri_encode() const {
	const CharString bytes = utf8();
	String result;
	rd_string_uri_encode(bytes.ptr(), bytes.length(), rd_allocate_string, &result);
	return result;
}

static String decode_uri(const String &p_uri, bool p_plus_as_space) {
	CharString bytes = p_uri.utf8();
	size_t length = rd_string_uri_decode(bytes.ptrw(), bytes.length(), p_plus_as_space);
	return String::utf8(bytes.get_data(), length);
}

String String::uri_decode() const {
	return decode_uri(*this, true);
}

String String::uri_file_decode() const {
	return decode_uri(*this, false);
}

String String::c_unescape() const {
	String escaped = *this;
	escaped = escaped.replace("\\a", "\a");
	escaped = escaped.replace("\\b", "\b");
	escaped = escaped.replace("\\f", "\f");
	escaped = escaped.replace("\\n", "\n");
	escaped = escaped.replace("\\r", "\r");
	escaped = escaped.replace("\\t", "\t");
	escaped = escaped.replace("\\v", "\v");
	escaped = escaped.replace("\\'", "\'");
	escaped = escaped.replace("\\\"", "\"");
	escaped = escaped.replace("\\\\", "\\");

	return escaped;
}

String String::c_escape() const {
	String escaped = *this;
	escaped = escaped.replace("\\", "\\\\");
	escaped = escaped.replace("\a", "\\a");
	escaped = escaped.replace("\b", "\\b");
	escaped = escaped.replace("\f", "\\f");
	escaped = escaped.replace("\n", "\\n");
	escaped = escaped.replace("\r", "\\r");
	escaped = escaped.replace("\t", "\\t");
	escaped = escaped.replace("\v", "\\v");
	escaped = escaped.replace("\'", "\\'");
	escaped = escaped.replace("\"", "\\\"");

	return escaped;
}

String String::c_escape_multiline() const {
	String escaped = *this;
	escaped = escaped.replace("\\", "\\\\");
	escaped = escaped.replace("\"", "\\\"");

	return escaped;
}

String String::json_escape() const {
	String escaped = *this;
	escaped = escaped.replace("\\", "\\\\");
	escaped = escaped.replace("\b", "\\b");
	escaped = escaped.replace("\f", "\\f");
	escaped = escaped.replace("\n", "\\n");
	escaped = escaped.replace("\r", "\\r");
	escaped = escaped.replace("\t", "\\t");
	escaped = escaped.replace("\v", "\\v");
	escaped = escaped.replace("\"", "\\\"");

	return escaped;
}

String String::xml_escape(bool p_escape_quotes) const {
	String str = *this;
	str = str.replace("&", "&amp;");
	str = str.replace("<", "&lt;");
	str = str.replace(">", "&gt;");
	if (p_escape_quotes) {
		str = str.replace("'", "&apos;");
		str = str.replace("\"", "&quot;");
	}
	/*
for (int i=1;i<32;i++) {
	char chr[2]={i,0};
	str=str.replace(chr,"&#"+String::num(i)+";");
}*/
	return str;
}

String String::xml_unescape() const {
	String result;
	rd_string_xml_unescape(ptr(), length(), rd_allocate_string, &result);
	return result;
}

String String::pad_decimals(int p_digits) const {
	String s = *this;
	int c = s.find_char('.');

	if (c == -1) {
		if (p_digits <= 0) {
			return s;
		}
		s += ".";
		c = s.length() - 1;
	} else {
		if (p_digits <= 0) {
			return s.substr(0, c);
		}
	}

	if (s.length() - (c + 1) > p_digits) {
		return s.substr(0, c + p_digits + 1);
	} else {
		int zeros_to_add = p_digits - s.length() + (c + 1);
		return s + String("0").repeat(zeros_to_add);
	}
}

String String::pad_zeros(int p_digits) const {
	String s = *this;
	int end = s.find_char('.');

	if (end == -1) {
		end = s.length();
	}

	if (end == 0) {
		return s;
	}

	int begin = 0;

	while (begin < end && !is_digit(s[begin])) {
		begin++;
	}

	int zeros_to_add = p_digits - (end - begin);

	if (zeros_to_add <= 0) {
		return s;
	} else {
		return s.insert(begin, String("0").repeat(zeros_to_add));
	}
}

String String::trim_prefix(const String &p_prefix) const {
	String s = *this;
	if (s.begins_with(p_prefix)) {
		return s.substr(p_prefix.length());
	}
	return s;
}

String String::trim_prefix(const char *p_prefix) const {
	String s = *this;
	if (s.begins_with(p_prefix)) {
		int prefix_length = strlen(p_prefix);
		return s.substr(prefix_length);
	}
	return s;
}

String String::trim_suffix(const String &p_suffix) const {
	String s = *this;
	if (s.ends_with(p_suffix)) {
		return s.substr(0, s.length() - p_suffix.length());
	}
	return s;
}

String String::trim_suffix(const char *p_suffix) const {
	String s = *this;
	if (s.ends_with(p_suffix)) {
		return s.substr(0, s.length() - strlen(p_suffix));
	}
	return s;
}

bool String::is_valid_int() const {
	return rd_string_valid_integer(ptr(), length(), false, false);
}

bool String::is_valid_hex_number(bool p_with_prefix) const {
	return rd_string_valid_integer(ptr(), length(), true, p_with_prefix);
}

bool String::is_valid_float() const {
	return rd_string_valid_float(ptr(), length());
}

String String::path_to_file(const String &p_path) const {
	// Don't get base dir for src, this is expected to be a dir already.
	String src = replace_char('\\', '/');
	String dst = p_path.replace_char('\\', '/').get_base_dir();
	String rel = src.path_to(dst);
	if (rel == dst) { // failed
		return p_path;
	} else {
		return rel + p_path.get_file();
	}
}

String String::path_to(const String &p_path) const {
	String src = replace_char('\\', '/');
	String dst = p_path.replace_char('\\', '/');
	if (!src.ends_with("/")) {
		src += "/";
	}
	if (!dst.ends_with("/")) {
		dst += "/";
	}

	if (src.begins_with("res://") && dst.begins_with("res://")) {
		src = src.replace("res://", "/");
		dst = dst.replace("res://", "/");

	} else if (src.begins_with("user://") && dst.begins_with("user://")) {
		src = src.replace("user://", "/");
		dst = dst.replace("user://", "/");

	} else if (src.begins_with("/") && dst.begins_with("/")) {
		//nothing
	} else {
		//dos style
		String src_begin = src.get_slicec('/', 0);
		String dst_begin = dst.get_slicec('/', 0);

		if (src_begin != dst_begin) {
			return p_path; //impossible to do this
		}

		src = src.substr(src_begin.length());
		dst = dst.substr(dst_begin.length());
	}

	//remove leading and trailing slash and split
	Vector<String> src_dirs = src.substr(1, src.length() - 2).split("/");
	Vector<String> dst_dirs = dst.substr(1, dst.length() - 2).split("/");

	//find common parent
	int common_parent = 0;

	while (true) {
		if (src_dirs.size() == common_parent) {
			break;
		}
		if (dst_dirs.size() == common_parent) {
			break;
		}
		if (src_dirs[common_parent] != dst_dirs[common_parent]) {
			break;
		}
		common_parent++;
	}

	common_parent--;

	int dirs_to_backtrack = (src_dirs.size() - 1) - common_parent;
	String dir = String("../").repeat(dirs_to_backtrack);

	for (int i = common_parent + 1; i < dst_dirs.size(); i++) {
		dir += dst_dirs[i] + "/";
	}

	if (dir.length() == 0) {
		dir = "./";
	}
	return dir;
}

bool String::is_valid_html_color() const {
	return Color::html_is_valid(*this);
}

// Changes made to the set of invalid filename characters must also be reflected in the String documentation for is_valid_filename.
static const char *invalid_filename_characters[] = { ":", "/", "\\", "?", "*", "\"", "|", "%", "<", ">" };

bool String::is_valid_filename() const {
	String stripped = strip_edges();
	if (*this != stripped) {
		return false;
	}

	if (stripped.is_empty()) {
		return false;
	}

	for (const char *ch : invalid_filename_characters) {
		if (contains(ch)) {
			return false;
		}
	}
	return true;
}

String String::validate_filename() const {
	String name = strip_edges();
	for (const char *ch : invalid_filename_characters) {
		name = name.replace(ch, "_");
	}
	return name;
}

bool String::is_valid_ip_address() const {
	return IPAddress::is_valid_ip_address(*this);
}

bool String::is_resource_file() const {
	return begins_with("res://") && find("::") == -1;
}

bool String::is_relative_path() const {
	return !is_absolute_path();
}

String String::get_base_dir() const {
	return substr(0, rd_string_base_dir_len(ptr(), length()));
}

String String::get_file() const {
	int sep = MAX(rfind_char('/'), rfind_char('\\'));
	if (sep == -1) {
		return *this;
	}

	return substr(sep + 1, length());
}

String String::get_extension() const {
	int pos = rfind_char('.');
	if (pos < 0 || pos < MAX(rfind_char('/'), rfind_char('\\'))) {
		return "";
	}

	return substr(pos + 1, length());
}

String String::path_join(const String &p_file) const {
	if (is_empty()) {
		return p_file;
	}
	if (operator[](length() - 1) == '/' || (p_file.size() > 0 && p_file.operator[](0) == '/')) {
		return *this + p_file;
	}
	return *this + "/" + p_file;
}

String String::property_name_encode() const {
	// Escape and quote strings with extended ASCII or further Unicode characters
	// as well as '"', '=' or ' ' (32)
	const char32_t *cstr = get_data();
	for (int i = 0; cstr[i]; i++) {
		if (cstr[i] == '=' || cstr[i] == '"' || cstr[i] == ';' || cstr[i] == '[' || cstr[i] == ']' || cstr[i] < 33 || cstr[i] > 126) {
			return "\"" + c_escape_multiline() + "\"";
		}
	}
	// Keep as is
	return *this;
}

// Changes made to the set of invalid characters must also be reflected in the String documentation.

static const char32_t invalid_node_name_characters[] = { '.', ':', '@', '/', '\"', UNIQUE_NODE_PREFIX[0], 0 };

String String::get_invalid_node_name_characters(bool p_allow_internal) {
	// Do not use this function for critical validation.
	String r;
	const char32_t *c = invalid_node_name_characters;
	while (*c) {
		if (p_allow_internal && *c == '@') {
			c++;
			continue;
		}

		if (c != invalid_node_name_characters) {
			r += " ";
		}
		r += String::chr(*c);
		c++;
	}
	return r;
}

String String::validate_node_name() const {
	// This is a critical validation in node addition, so it must be optimized.
	const char32_t *cn = ptr();
	if (cn == nullptr) {
		return String();
	}
	bool valid = true;
	uint32_t idx = 0;
	while (cn[idx]) {
		const char32_t *c = invalid_node_name_characters;
		while (*c) {
			if (cn[idx] == *c) {
				valid = false;
				break;
			}
			c++;
		}
		if (!valid) {
			break;
		}
		idx++;
	}

	if (valid) {
		return *this;
	}

	String validated = *this;
	char32_t *nn = validated.ptrw();
	while (nn[idx]) {
		const char32_t *c = invalid_node_name_characters;
		while (*c) {
			if (nn[idx] == *c) {
				nn[idx] = '_';
				break;
			}
			c++;
		}
		idx++;
	}

	return validated;
}

String String::get_basename() const {
	int pos = rfind_char('.');
	if (pos < 0 || pos < MAX(rfind_char('/'), rfind_char('\\'))) {
		return *this;
	}

	return substr(0, pos);
}

String itos(int64_t p_val) {
	return String::num_int64(p_val);
}

String uitos(uint64_t p_val) {
	return String::num_uint64(p_val);
}

String rtos(double p_val) {
	return String::num(p_val);
}

String rtoss(double p_val) {
	return String::num_scientific(p_val);
}

// Right-pad with a character.
String String::rpad(int p_min_length, const String &p_character) const {
	String s = *this;
	int padding = p_min_length - s.length();
	if (padding > 0) {
		s += p_character.repeat(padding);
	}
	return s;
}

// Left-pad with a character.
String String::lpad(int p_min_length, const String &p_character) const {
	String s = *this;
	int padding = p_min_length - s.length();
	if (padding > 0) {
		s = p_character.repeat(padding) + s;
	}
	return s;
}

// sprintf is implemented in GDScript via:
//   "fish %s pie" % "frog"
//   "fish %s %d pie" % ["frog", 12]
// In case of an error, the string returned is the error description and "error" is true.
String String::sprintf(const Span<Variant> &p_values, bool *r_error) const {
	static const String ZERO("0");
	static const String SPACE(" ");
	static const String MINUS("-");
	static const String PLUS("+");

	LocalVector<bool> used_args;
	used_args.resize_initialized(p_values.size());
	String formatted;
	char32_t *self = (char32_t *)get_data();
	bool in_format = false;
	uint64_t value_index = 0;
	int selected_index = -1;
	int min_chars = 0;
	int min_decimals = 0;
	bool in_decimals = false;
	bool pad_with_zeros = false;
	bool left_justified = false;
	bool show_sign = false;
	bool as_unsigned = false;

	if (r_error) {
		*r_error = true;
	}

	for (; *self; self++) {
		const char32_t c = *self;

		if (in_format) { // We have % - let's see what else we get.
			switch (c) {
				case '%': { // Replace %% with %
					formatted += c;
					in_format = false;
					break;
				}
				case 'd': // Integer (signed)
				case 'o': // Octal
				case 'x': // Hexadecimal (lowercase)
				case 'X': { // Hexadecimal (uppercase)
					uint64_t index = (selected_index >= 0 ? selected_index : value_index);
					if (index >= p_values.size()) {
						return "not enough arguments for format string";
					}

					if (!p_values[index].is_num()) {
						return "a number is required";
					}

					int64_t value = p_values[index];
					int base = 16;
					bool capitalize = false;
					switch (c) {
						case 'd':
							base = 10;
							break;
						case 'o':
							base = 8;
							break;
						case 'x':
							break;
						case 'X':
							capitalize = true;
							break;
					}
					// Get basic number.
					String str;
					if (!as_unsigned) {
						if (value == INT64_MIN) { // INT64_MIN can't be represented as positive value.
							str = String::num_int64(value, base, capitalize).trim_prefix("-");
						} else {
							str = String::num_int64(Math::abs(value), base, capitalize);
						}
					} else {
						uint64_t uvalue = *((uint64_t *)&value);
						// In unsigned hex, if the value fits in 32 bits, trim it down to that.
						if (base == 16 && value < 0 && value >= INT32_MIN) {
							uvalue &= 0xffffffff;
						}
						str = String::num_uint64(uvalue, base, capitalize);
					}
					int number_len = str.length();

					bool negative = value < 0 && !as_unsigned;

					// Padding.
					int pad_chars_count = (negative || show_sign) ? min_chars - 1 : min_chars;
					const String &pad_char = pad_with_zeros ? ZERO : SPACE;
					if (left_justified) {
						str = str.rpad(pad_chars_count, pad_char);
					} else {
						str = str.lpad(pad_chars_count, pad_char);
					}

					// Sign.
					if (show_sign || negative) {
						const String &sign_char = negative ? MINUS : PLUS;
						if (left_justified) {
							str = str.insert(0, sign_char);
						} else {
							str = str.insert(pad_with_zeros ? 0 : str.length() - number_len, sign_char);
						}
					}

					formatted += str;
					if (selected_index == -1) {
						++value_index;
					}
					used_args[index] = true;
					in_format = false;

					break;
				}
				case 'f': { // Float
					uint64_t index = (selected_index >= 0 ? selected_index : value_index);
					if (index >= p_values.size()) {
						return "not enough arguments for format string";
					}

					if (!p_values[index].is_num()) {
						return "a number is required";
					}

					double value = p_values[index];
					bool is_negative = std::signbit(value);
					String str = String::num(Math::abs(value), min_decimals);
					const bool is_finite = Math::is_finite(value);

					// Pad decimals out.
					if (is_finite) {
						str = str.pad_decimals(min_decimals);
					}

					int initial_len = str.length();

					// Padding. Leave room for sign later if required.
					int pad_chars_count = (is_negative || show_sign) ? min_chars - 1 : min_chars;
					const String &pad_char = (pad_with_zeros && is_finite) ? ZERO : SPACE; // Never pad NaN or inf with zeros
					if (left_justified) {
						str = str.rpad(pad_chars_count, pad_char);
					} else {
						str = str.lpad(pad_chars_count, pad_char);
					}

					// Add sign if needed.
					if (show_sign || is_negative) {
						const String &sign_char = is_negative ? MINUS : PLUS;
						if (left_justified) {
							str = str.insert(0, sign_char);
						} else {
							str = str.insert(pad_with_zeros ? 0 : str.length() - initial_len, sign_char);
						}
					}

					formatted += str;
					if (selected_index == -1) {
						++value_index;
					}
					used_args[index] = true;
					in_format = false;
					break;
				}
				case 'v': { // Vector2/3/4/2i/3i/4i
					uint64_t index = (selected_index >= 0 ? selected_index : value_index);
					if (index >= p_values.size()) {
						return "not enough arguments for format string";
					}

					int count;
					switch (p_values[index].get_type()) {
						case Variant::VECTOR2:
						case Variant::VECTOR2I: {
							count = 2;
						} break;
						case Variant::VECTOR3:
						case Variant::VECTOR3I: {
							count = 3;
						} break;
						case Variant::VECTOR4:
						case Variant::VECTOR4I: {
							count = 4;
						} break;
						default: {
							return "%v requires a vector type (Vector2/3/4/2i/3i/4i)";
						}
					}

					Vector4 vec = p_values[index];
					String str = "(";
					for (int i = 0; i < count; i++) {
						double val = vec[i];
						String number_str = String::num(Math::abs(val), min_decimals);
						const bool is_finite = Math::is_finite(val);

						// Pad decimals out.
						if (is_finite) {
							number_str = number_str.pad_decimals(min_decimals);
						}

						int initial_len = number_str.length();

						// Padding. Leave room for sign later if required.
						int pad_chars_count = val < 0 ? min_chars - 1 : min_chars;
						const String &pad_char = (pad_with_zeros && is_finite) ? ZERO : SPACE; // Never pad NaN or inf with zeros
						if (left_justified) {
							number_str = number_str.rpad(pad_chars_count, pad_char);
						} else {
							number_str = number_str.lpad(pad_chars_count, pad_char);
						}

						// Add sign if needed.
						if (val < 0) {
							if (left_justified) {
								number_str = number_str.insert(0, MINUS);
							} else {
								number_str = number_str.insert(pad_with_zeros ? 0 : number_str.length() - initial_len, MINUS);
							}
						}

						// Add number to combined string
						str += number_str;

						if (i < count - 1) {
							str += ", ";
						}
					}
					str += ")";

					formatted += str;
					if (selected_index == -1) {
						++value_index;
					}
					used_args[index] = true;
					in_format = false;
					break;
				}
				case 's': { // String
					uint64_t index = (selected_index >= 0 ? selected_index : value_index);
					if (index >= p_values.size()) {
						return "not enough arguments for format string";
					}

					String str = p_values[index];
					// Padding.
					if (left_justified) {
						str = str.rpad(min_chars);
					} else {
						str = str.lpad(min_chars);
					}

					formatted += str;
					if (selected_index == -1) {
						++value_index;
					}
					used_args[index] = true;
					in_format = false;
					break;
				}
				case 'c': {
					uint64_t index = (selected_index >= 0 ? selected_index : value_index);
					if (index >= p_values.size()) {
						return "not enough arguments for format string";
					}

					// Convert to character.
					String str;
					if (p_values[index].is_num()) {
						int value = p_values[index];
						if (value < 0) {
							return "unsigned integer is lower than minimum";
						} else if (value >= 0xd800 && value <= 0xdfff) {
							return "unsigned integer is invalid Unicode character";
						} else if (value > 0x10ffff) {
							return "unsigned integer is greater than maximum";
						}
						str = chr(p_values[index]);
					} else if (p_values[index].get_type() == Variant::STRING) {
						str = p_values[index];
						if (str.length() != 1) {
							return "%c requires number or single-character string";
						}
					} else {
						return "%c requires number or single-character string";
					}

					// Padding.
					if (left_justified) {
						str = str.rpad(min_chars);
					} else {
						str = str.lpad(min_chars);
					}

					formatted += str;
					if (selected_index == -1) {
						++value_index;
					}
					used_args[index] = true;
					in_format = false;
					break;
				}
				case '-': { // Left justify
					left_justified = true;
					break;
				}
				case '+': { // Show + if positive.
					show_sign = true;
					break;
				}
				case 'u': { // Treat as unsigned (for int/hex).
					as_unsigned = true;
					break;
				}
				case '0':
				case '1':
				case '2':
				case '3':
				case '4':
				case '5':
				case '6':
				case '7':
				case '8':
				case '9': {
					int n = c - '0';
					if (in_decimals) {
						min_decimals *= 10;
						min_decimals += n;
					} else {
						if (c == '0' && min_chars == 0) {
							if (left_justified) {
								WARN_PRINT("'0' flag ignored with '-' flag in string format");
							} else {
								pad_with_zeros = true;
							}
						} else {
							min_chars *= 10;
							min_chars += n;
						}
					}
					break;
				}
				case '$': {
					if (min_chars > 0) {
						selected_index = min_chars - 1;
					}
					min_chars = 0;
					pad_with_zeros = false;
					break;
				}
				case '.': { // Float/Vector separator.
					if (in_decimals) {
						return "too many decimal points in format";
					}
					in_decimals = true;
					min_decimals = 0; // We want to add the value manually.
					break;
				}

				case '*': { // Dynamic width, based on value.
					uint64_t index = (selected_index >= 0 ? selected_index : value_index);
					if (index >= p_values.size()) {
						return "not enough arguments for format string";
					}

					Variant::Type value_type = p_values[index].get_type();
					if (!p_values[index].is_num() &&
							value_type != Variant::VECTOR2 && value_type != Variant::VECTOR2I &&
							value_type != Variant::VECTOR3 && value_type != Variant::VECTOR3I &&
							value_type != Variant::VECTOR4 && value_type != Variant::VECTOR4I) {
						return "* wants number or vector";
					}

					int size = p_values[index];

					if (in_decimals) {
						min_decimals = size;
					} else {
						min_chars = size;
					}
					if (selected_index == -1) {
						++value_index;
					}
					used_args[index] = true;
					break;
				}

				default: {
					return "unsupported format character";
				}
			}
		} else { // Not in format string.
			switch (c) {
				case '%':
					in_format = true;
					// Back to defaults:
					min_chars = 0;
					min_decimals = 6;
					pad_with_zeros = false;
					left_justified = false;
					show_sign = false;
					in_decimals = false;
					selected_index = -1;
					break;
				default:
					formatted += c;
			}
		}
	}

	if (in_format) {
		return "incomplete format";
	}

	for (const bool &b : used_args) {
		if (!b) {
			return "not all arguments converted during string formatting";
		}
	}

	if (r_error) {
		*r_error = false;
	}
	return formatted;
}

String String::quote(const String &p_quotechar) const {
	return p_quotechar + *this + p_quotechar;
}

String String::unquote() const {
	if (!is_quoted()) {
		return *this;
	}

	return substr(1, length() - 2);
}

Vector<uint8_t> String::to_ascii_buffer() const {
	const String *s = this;
	if (s->is_empty()) {
		return Vector<uint8_t>();
	}
	CharString charstr = s->ascii();

	Vector<uint8_t> retval;
	size_t len = charstr.length();
	retval.resize_uninitialized(len);
	uint8_t *w = retval.ptrw();
	memcpy(w, charstr.ptr(), len);

	return retval;
}

Vector<uint8_t> String::to_utf8_buffer() const {
	const String *s = this;
	if (s->is_empty()) {
		return Vector<uint8_t>();
	}
	CharString charstr = s->utf8();

	Vector<uint8_t> retval;
	size_t len = charstr.length();
	retval.resize_uninitialized(len);
	uint8_t *w = retval.ptrw();
	memcpy(w, charstr.ptr(), len);

	return retval;
}

Vector<uint8_t> String::to_utf16_buffer() const {
	const String *s = this;
	if (s->is_empty()) {
		return Vector<uint8_t>();
	}
	Char16String charstr = s->utf16();

	Vector<uint8_t> retval;
	size_t len = charstr.length() * sizeof(char16_t);
	retval.resize_uninitialized(len);
	uint8_t *w = retval.ptrw();
	memcpy(w, (const void *)charstr.ptr(), len);

	return retval;
}

Vector<uint8_t> String::to_utf32_buffer() const {
	const String *s = this;
	if (s->is_empty()) {
		return Vector<uint8_t>();
	}

	Vector<uint8_t> retval;
	size_t len = s->length() * sizeof(char32_t);
	retval.resize_uninitialized(len);
	uint8_t *w = retval.ptrw();
	memcpy(w, (const void *)s->ptr(), len);

	return retval;
}

Vector<uint8_t> String::to_wchar_buffer() const {
#ifdef WINDOWS_ENABLED
	return to_utf16_buffer();
#else
	return to_utf32_buffer();
#endif
}

Vector<uint8_t> String::to_multibyte_char_buffer(const String &p_encoding) const {
	return OS::get_singleton()->string_to_multibyte(p_encoding, *this);
}

#ifdef TOOLS_ENABLED
/**
 * "Tools TRanslate". Performs string replacement for internationalization
 * within the editor. A translation context can optionally be specified to
 * disambiguate between identical source strings in translations. When
 * placeholders are desired, use `vformat(TTR("Example: %s"), some_string)`.
 * If a string mentions a quantity (and may therefore need a dynamic plural form),
 * use `TTRN()` instead of `TTR()`.
 *
 * NOTE: Only use `TTR()` in editor-only code (typically within the `editor/` folder).
 * For translations that can be supplied by exported projects, use `RTR()` instead.
 */
String TTR(const String &p_text, const String &p_context) {
	if (TranslationServer::get_singleton()) {
		return TranslationServer::get_singleton()->get_editor_domain()->translate(p_text, p_context);
	}

	return p_text;
}

/**
 * "Tools TRanslate for N items". Performs string replacement for
 * internationalization within the editor. A translation context can optionally
 * be specified to disambiguate between identical source strings in
 * translations. Use `TTR()` if the string doesn't need dynamic plural form.
 * When placeholders are desired, use
 * `vformat(TTRN("%d item", "%d items", some_integer), some_integer)`.
 * The placeholder must be present in both strings to avoid run-time warnings in `vformat()`.
 *
 * NOTE: Only use `TTRN()` in editor-only code (typically within the `editor/` folder).
 * For translations that can be supplied by exported projects, use `RTRN()` instead.
 */
String TTRN(const String &p_text, const String &p_text_plural, int p_n, const String &p_context) {
	if (TranslationServer::get_singleton()) {
		return TranslationServer::get_singleton()->get_editor_domain()->translate_plural(p_text, p_text_plural, p_n, p_context);
	}

	// Return message based on English plural rule if translation is not possible.
	if (p_n == 1) {
		return p_text;
	}
	return p_text_plural;
}

/**
 * "Docs TRanslate". Used for the editor class reference documentation,
 * handling descriptions extracted from the XML.
 * It also replaces `$DOCS_URL` with the actual URL to the documentation's branch,
 * to allow dehardcoding it in the XML and doing proper substitutions everywhere.
 */
String DTR(const String &p_text, const String &p_context) {
	// Comes straight from the XML, so remove indentation and any trailing whitespace.
	const String text = p_text.dedent().strip_edges();

	if (TranslationServer::get_singleton()) {
		return String(TranslationServer::get_singleton()->get_doc_domain()->translate(text, p_context)).replace("$DOCS_URL", GODOT_VERSION_DOCS_URL);
	}

	return text.replace("$DOCS_URL", GODOT_VERSION_DOCS_URL);
}

/**
 * "Docs TRanslate for N items". Used for the editor class reference documentation
 * (with support for plurals), handling descriptions extracted from the XML.
 * It also replaces `$DOCS_URL` with the actual URL to the documentation's branch,
 * to allow dehardcoding it in the XML and doing proper substitutions everywhere.
 */
String DTRN(const String &p_text, const String &p_text_plural, int p_n, const String &p_context) {
	const String text = p_text.dedent().strip_edges();
	const String text_plural = p_text_plural.dedent().strip_edges();

	if (TranslationServer::get_singleton()) {
		return String(TranslationServer::get_singleton()->get_doc_domain()->translate_plural(text, text_plural, p_n, p_context)).replace("$DOCS_URL", GODOT_VERSION_DOCS_URL);
	}

	// Return message based on English plural rule if translation is not possible.
	if (p_n == 1) {
		return text.replace("$DOCS_URL", GODOT_VERSION_DOCS_URL);
	}
	return text_plural.replace("$DOCS_URL", GODOT_VERSION_DOCS_URL);
}
#endif

/**
 * "Run-time TRanslate". Performs string replacement for internationalization
 * without the editor. A translation context can optionally be specified to
 * disambiguate between identical source strings in translations. When
 * placeholders are desired, use `vformat(RTR("Example: %s"), some_string)`.
 * If a string mentions a quantity (and may therefore need a dynamic plural form),
 * use `RTRN()` instead of `RTR()`.
 *
 * NOTE: Do not use `RTR()` in editor-only code (typically within the `editor/`
 * folder). For editor translations, use `TTR()` instead.
 */
String RTR(const String &p_text, const String &p_context) {
	if (TranslationServer::get_singleton()) {
#ifdef TOOLS_ENABLED
		String rtr = TranslationServer::get_singleton()->get_editor_domain()->translate(p_text, p_context);
		if (!rtr.is_empty() && rtr != p_text) {
			return rtr;
		}
#endif // TOOLS_ENABLED
		return TranslationServer::get_singleton()->translate(p_text, p_context);
	}

	return p_text;
}

/**
 * "Run-time TRanslate for N items". Performs string replacement for
 * internationalization without the editor. A translation context can optionally
 * be specified to disambiguate between identical source strings in translations.
 * Use `RTR()` if the string doesn't need dynamic plural form. When placeholders
 * are desired, use `vformat(RTRN("%d item", "%d items", some_integer), some_integer)`.
 * The placeholder must be present in both strings to avoid run-time warnings in `vformat()`.
 *
 * NOTE: Do not use `RTRN()` in editor-only code (typically within the `editor/`
 * folder). For editor translations, use `TTRN()` instead.
 */
String RTRN(const String &p_text, const String &p_text_plural, int p_n, const String &p_context) {
	if (TranslationServer::get_singleton()) {
#ifdef TOOLS_ENABLED
		String rtr = TranslationServer::get_singleton()->get_editor_domain()->translate_plural(p_text, p_text_plural, p_n, p_context);
		if (!rtr.is_empty() && rtr != p_text && rtr != p_text_plural) {
			return rtr;
		}
#endif // TOOLS_ENABLED
		return TranslationServer::get_singleton()->translate_plural(p_text, p_text_plural, p_n, p_context);
	}

	// Return message based on English plural rule if translation is not possible.
	if (p_n == 1) {
		return p_text;
	}
	return p_text_plural;
}
