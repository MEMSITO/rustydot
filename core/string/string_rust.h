/**************************************************************************/
/*  string_rust.h                                                         */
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

#include <cstddef>
#include <cstdint>

struct CharRange;

extern "C" {
char32_t rd_string_upper(char32_t p_char);
char32_t rd_string_lower(char32_t p_char);
int32_t rd_string_find(const char32_t *p_text, size_t p_len, const char32_t *p_key, size_t p_key_len, int32_t p_from, bool p_reverse, bool p_nocase);
int32_t rd_string_find_bytes(const char32_t *p_text, size_t p_len, const char *p_key, size_t p_key_len, int32_t p_from, bool p_reverse, bool p_nocase);
int32_t rd_string_count(const char32_t *p_text, size_t p_len, const char32_t *p_key, size_t p_key_len, int32_t p_from, int32_t p_to, bool p_nocase);
int32_t rd_string_count_bytes(const char32_t *p_text, size_t p_len, const char *p_key, size_t p_key_len, int32_t p_from, int32_t p_to, bool p_nocase);
bool rd_string_match(const char32_t *p_text, size_t p_len, const char32_t *p_pattern, size_t p_pattern_len, bool p_nocase);
bool rd_string_subsequence(const char32_t *p_key, size_t p_key_len, const char32_t *p_text, size_t p_len, bool p_nocase);
float rd_string_similarity(const char32_t *p_text, size_t p_len, const char32_t *p_other, size_t p_other_len);
int8_t rd_string_compare(const char32_t *p_text, size_t p_len, const char32_t *p_other, size_t p_other_len, bool p_nocase, bool p_natural, bool p_file);
using RdStringError = void (*)(const void *p_context, size_t p_offset, uint32_t p_value);
bool rd_string_decode_bytes(const char *p_src, size_t p_len, bool p_latin1, char32_t *r_dst, RdStringError p_report, const void *p_context);
bool rd_string_decode_utf32(const char32_t *p_src, size_t p_len, char32_t *r_dst, RdStringError p_report, const void *p_context);
void rd_string_encode_bytes(const char32_t *p_src, size_t p_len, bool p_latin1, char *r_dst, RdStringError p_report, const void *p_context);
size_t rd_string_decode_utf8(const char *p_src, size_t p_len, char32_t *r_dst, bool *r_valid, RdStringError p_report, const void *p_context);
size_t rd_string_decode_utf16(const char16_t *p_src, size_t p_len, bool p_little_endian, char32_t *r_dst, bool *r_valid, RdStringError p_report, const void *p_context);
// A null destination measures the encoded length. Each pass uses the same width rules.
size_t rd_string_encode_utf8(const char32_t *p_src, size_t p_len, char *r_dst, uint8_t *r_widths, RdStringError p_report, const void *p_context);
size_t rd_string_encode_utf16(const char32_t *p_src, size_t p_len, char16_t *r_dst, RdStringError p_report, const void *p_context);
void rd_string_change_case(const char32_t *p_src, size_t p_len, char32_t *r_dst, bool p_upper);
void rd_string_hex_encode(const uint8_t *p_src, size_t p_len, char32_t *r_dst);
int32_t rd_string_hex_decode(const char32_t *p_src, size_t p_len, uint8_t *r_dst);
using RdStringOutput = char32_t *(*)(void *p_context, size_t p_length);
struct RdCharRanges {
	const CharRange *data;
	size_t count;
};
void rd_string_separate_words(const char32_t *p_text, size_t p_len, RdCharRanges p_upper, RdCharRanges p_lower, RdStringOutput p_allocate, void *p_context);
bool rd_string_valid_identifier(const char32_t *p_text, size_t p_len, RdCharRanges p_start, RdCharRanges p_continue);
void rd_string_validate_identifier(const char32_t *p_text, size_t p_len, RdCharRanges p_start, RdCharRanges p_continue, RdStringOutput p_allocate, void *p_context);
bool rd_string_valid_unicode(const char32_t *p_text, size_t p_len);
void rd_string_simplify_path(const char32_t *p_src, size_t p_len, RdStringOutput p_allocate, void *p_context);
bool rd_string_absolute_path(const char32_t *p_src, size_t p_len);
using RdNodePathPart = void (*)(void *p_context, int32_t p_start, int32_t p_len, bool p_subname);
bool rd_node_path_parse(const char32_t *p_src, size_t p_len, RdNodePathPart p_part, void *p_context);
void rd_string_pseudolocalize(const char32_t *p_src, size_t p_len, bool p_override, bool p_double_vowels, bool p_accents, bool p_bidi, bool p_skip_placeholders, RdStringOutput p_allocate, void *p_context);
void rd_string_localize_digits(char32_t *p_text, size_t p_len, const char32_t *p_digits, bool p_parse);
uint32_t rd_translation_hash(uint32_t p_seed, const char *p_text);
struct RdTranslationEntry {
	const char *key;
	uint32_t offset;
	uint32_t compressed_size;
	uint32_t original_size;
};
using RdBucketOutput = int32_t *(*)(void *p_context, size_t p_words);
bool rd_translation_build_index(const RdTranslationEntry *p_entries, size_t p_count, int32_t *r_hash_table, size_t p_buckets, RdBucketOutput p_allocate, void *p_context);
struct RdNameTable;
RdNameTable *rd_name_table_new();
void rd_name_table_free(RdNameTable *p_table);
void *rd_name_find(const RdNameTable *p_table, uint32_t p_hash, const char32_t *p_name, size_t p_len);
void *rd_name_find_bytes(const RdNameTable *p_table, uint32_t p_hash, const char *p_name, size_t p_len);
void rd_name_insert(RdNameTable *p_table, uint32_t p_hash, void *p_entry, const char32_t *p_name, size_t p_len);
void rd_name_remove(RdNameTable *p_table, uint32_t p_hash, void *p_entry);
// Negative lengths select NUL termination. Counted inputs include embedded zeroes.
uint32_t rd_string_hash8(const char *p_key, int64_t p_len);
uint32_t rd_string_hash16(const void *p_key, int64_t p_len);
uint32_t rd_string_hash32(const void *p_key, int64_t p_len);
uint64_t rd_string_hash64(const char32_t *p_key);
struct RdStringRange {
	int32_t start;
	int32_t length;
};
struct RdUrlParts {
	RdStringRange scheme;
	RdStringRange host;
	RdStringRange path;
	RdStringRange fragment;
	RdStringRange port;
};
bool rd_string_parse_url(const char32_t *p_text, size_t p_len, RdUrlParts *r_parts);
size_t rd_string_base_dir_len(const char32_t *p_text, size_t p_len);
using RdStringSpan = void (*)(void *p_context, int32_t p_start, int32_t p_length);
void rd_string_split(const char32_t *p_text, size_t p_len, const char32_t *p_key, size_t p_key_len, bool p_allow_empty, int32_t p_maxsplit, bool p_reverse, RdStringSpan p_emit, void *p_context);
void rd_string_split_bytes(const char32_t *p_text, size_t p_len, const char *p_key, size_t p_key_len, bool p_allow_empty, int32_t p_maxsplit, bool p_reverse, RdStringSpan p_emit, void *p_context);
void rd_string_split_spaces(const char32_t *p_text, size_t p_len, int32_t p_maxsplit, RdStringSpan p_emit, void *p_context);
void rd_string_slice(const char32_t *p_text, size_t p_len, const char32_t *p_key, size_t p_key_len, int32_t p_slice, RdStringRange *r_part);
void rd_string_slice_bytes(const char32_t *p_text, size_t p_len, const char *p_key, size_t p_key_len, int32_t p_slice, RdStringRange *r_part);
void rd_string_uri_encode(const char *p_src, size_t p_len, RdStringOutput p_allocate, void *p_context);
size_t rd_string_uri_decode(char *p_buffer, size_t p_len, bool p_plus_as_space);
void rd_string_strip_edges(const char32_t *p_src, size_t p_len, bool p_left, bool p_right, RdStringRange *r_part);
void rd_string_strip_chars(const char32_t *p_src, size_t p_len, const char32_t *p_chars, size_t p_char_count, bool p_left, RdStringRange *r_part);
void rd_string_strip_escapes(const char32_t *p_src, size_t p_len, RdStringOutput p_allocate, void *p_context);
void rd_string_xml_unescape(const char32_t *p_text, size_t p_len, RdStringOutput p_allocate, void *p_context);
bool rd_fuzzy_match(const char32_t *p_token, size_t p_token_len, const char32_t *p_target, size_t p_len, int32_t p_offset, int32_t p_misses, bool p_exact, RdStringSpan p_run, void *p_context);
bool rd_fuzzy_best(const char32_t *p_token, size_t p_token_len, const char32_t *p_target, const char32_t *p_original, size_t p_len, int32_t p_offset, int32_t p_misses, bool p_exact, int32_t p_dir, const RdStringRange *p_used, size_t p_used_len, RdStringSpan p_run, void *p_context, int32_t *r_score);
void rd_string_format_integer(uint64_t p_magnitude, bool p_negative, uint32_t p_base, bool p_upper, RdStringOutput p_allocate, void *p_context);
int64_t rd_string_parse_radix(const char32_t *p_src, size_t p_len, uint32_t p_base, int32_t *r_invalid, bool *r_overflow);
int64_t rd_string_integer8(const char *p_src, size_t p_len, bool p_stop_at_dot, bool *r_overflow);
int64_t rd_string_integer16(const void *p_src, size_t p_len, bool p_stop_at_dot, bool *r_overflow);
int64_t rd_string_integer32(const void *p_src, size_t p_len, bool p_stop_at_dot, bool *r_overflow);
int64_t rd_string_scan_integer(const char32_t *p_src, size_t p_len, bool *r_overflow);
double rd_string_float8(const char *p_src, size_t *r_consumed, bool *r_clamped);
double rd_string_float16(const void *p_src, size_t *r_consumed, bool *r_clamped);
double rd_string_float32(const void *p_src, size_t *r_consumed, bool *r_clamped);
bool rd_string_numeric(const char32_t *p_src, size_t p_len);
bool rd_string_valid_integer(const char32_t *p_src, size_t p_len, bool p_hex, bool p_prefix);
bool rd_string_valid_float(const char32_t *p_src, size_t p_len);
bool rd_string_replace(const char32_t *p_text, size_t p_len, const char32_t *p_key, size_t p_key_len, const char32_t *p_with, size_t p_with_len, int32_t p_from, bool p_nocase, bool p_first, RdStringOutput p_allocate, void *p_context);
bool rd_string_replace_bytes(const char32_t *p_text, size_t p_len, const char *p_key, size_t p_key_len, const char *p_with, size_t p_with_len, int32_t p_from, bool p_nocase, bool p_first, RdStringOutput p_allocate, void *p_context);
bool rd_string_replace_chars(const char32_t *p_text, size_t p_len, const char32_t *p_keys, size_t p_key_len, char32_t p_with, RdStringOutput p_allocate, void *p_context);
bool rd_string_replace_chars_bytes(const char32_t *p_text, size_t p_len, const char *p_keys, size_t p_key_len, char32_t p_with, RdStringOutput p_allocate, void *p_context);
struct RdStringPiece {
	const void *data;
	size_t length;
	bool bytes;
};
void rd_string_join(const RdStringPiece *p_parts, size_t p_count, const char32_t *p_separator, size_t p_separator_len, RdStringOutput p_allocate, void *p_context);
void rd_string_indent(const char32_t *p_text, size_t p_len, const char32_t *p_prefix, size_t p_prefix_len, RdStringOutput p_allocate, void *p_context);
void rd_string_dedent(const char32_t *p_text, size_t p_len, RdStringOutput p_allocate, void *p_context);
void rd_string_repeat(const char32_t *p_text, size_t p_len, int32_t p_count, RdStringOutput p_allocate, void *p_context);
void rd_string_reverse(const char32_t *p_text, size_t p_len, char32_t *r_dest);
using RdStringColor = void (*)(const char32_t *p_name, size_t p_len, int32_t *r_rgb);
void rd_string_rich_text(const char32_t *p_text, size_t p_len, RdStringColor p_color, RdStringOutput p_allocate, void *p_context);
bool rd_string_plural_parts(const char32_t *p_rule, size_t p_len, RdStringRange *r_condition, RdStringRange *r_true, RdStringRange *r_false);
}
