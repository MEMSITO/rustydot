/**************************************************************************/
/*  io_rust.h                                                             */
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

extern "C" {
// UID output holds up to 19 UTF-32 code points, without a terminator.
size_t rd_io_uid_encode(int64_t p_id, char32_t *r_text);
int64_t rd_io_uid_decode(const char32_t *p_text, size_t p_len);
bool rd_io_ip_parse(const char32_t *p_text, size_t p_len, uint8_t r_address[16]);
void rd_io_ip_format(const uint8_t p_address[16], char r_text[40]);

uint64_t rd_io_available(uint64_t p_size, uint64_t p_position, uint64_t p_requested);
uint64_t rd_io_read(const uint8_t *p_data, uint64_t p_size, uint64_t p_position, uint8_t *r_dst, uint64_t p_requested);
uint64_t rd_io_write(uint8_t *p_data, uint64_t p_size, uint64_t p_position, const uint8_t *p_src, uint64_t p_requested);

struct RdIoField {
	const char32_t *data;
	size_t length;
};
using RdIoEmit = void (*)(void *, const char32_t *, size_t);
bool rd_io_csv_continues(const char32_t *p_text, size_t p_len);
bool rd_io_csv_parse(const char32_t *p_text, size_t p_len, char32_t p_delimiter, RdIoEmit p_emit, void *p_context);
void rd_io_csv_encode(const RdIoField *p_fields, size_t p_len, char32_t p_delimiter, RdIoEmit p_emit, void *p_context);

using RdIoPeek = void (*)(const void *p_context, int32_t p_offset, uint8_t *r_header);
// Returns the number of complete packets or the first payload size (-1 if incomplete).
int32_t rd_io_packet_scan(const void *p_context, RdIoPeek p_peek, int32_t p_available, bool p_count);
bool rd_io_packet_encode(uint8_t *r_dst, size_t p_capacity, const uint8_t *p_src, size_t p_len);

struct RdIoResponse {
	int64_t size;
	int32_t status;
	bool chunked;
	bool until_eof;
};
int32_t rd_io_http_header(const char32_t *p_text, size_t p_length);
int32_t rd_io_http_chunk(const uint8_t *p_data, size_t p_length);
void rd_io_http_response(const char32_t *p_text, size_t p_length, bool p_head, RdIoEmit p_emit, void *p_context, RdIoResponse *r_response);

struct RdIoXmlNode {
	size_t consumed;
	size_t lines;
	size_t start;
	size_t length;
	int32_t type;
	bool empty;
};
using RdIoAttribute = void (*)(void *, const char *, size_t, const char *, size_t);
void rd_io_xml_next(const char *p_data, size_t p_length, RdIoAttribute p_emit, void *p_context, RdIoXmlNode *r_node);

enum class RdIoJsonEvent : int32_t {
	NIL,
	BOOL,
	NUMBER,
	STRING,
	KEY,
	ARRAY,
	OBJECT,
	END,
	ERROR_MESSAGE,
	EXPONENT_CLAMPED
};
using RdIoJsonEmit = void (*)(void *, RdIoJsonEvent, const char32_t *, size_t, double);
// The input must be NUL-terminated. Its length excludes the NUL.
int32_t rd_io_json_parse(const char32_t *p_text, size_t p_length, size_t p_depth_limit, RdIoJsonEmit p_emit, void *p_context, int32_t *r_line);

int32_t rd_io_pixel_size(int32_t p_format);
int32_t rd_io_block_size(int32_t p_format);
uint64_t rd_io_shift_pixels(int32_t p_format, uint64_t p_pixels);

struct RdIoLayout {
	int64_t bytes;
	int32_t width;
	int32_t height;
	int32_t levels;
};
void rd_io_image_layout(int32_t p_width, int32_t p_height, int32_t p_format, int64_t p_levels, bool p_physical, RdIoLayout *r_layout);
enum class RdIoTransform : int32_t {
	CLOCKWISE_90,
	COUNTERCLOCKWISE_90,
	HALF_TURN,
	FLIP_X,
	FLIP_Y
};
struct RdIoImage {
	uint8_t *data;
	size_t length;
	size_t width;
	size_t height;
};
struct RdIoImageView {
	const uint8_t *data;
	size_t length;
	size_t width;
	size_t height;
};
bool rd_io_image_transform(const RdIoImage *p_image, size_t p_pixel_size, RdIoTransform p_op);
// The source and destination must be distinct, initialized image buffers.
bool rd_io_image_convert(const uint8_t *p_src, size_t p_src_size, int32_t p_from, uint8_t *r_dst, size_t p_dst_size, int32_t p_to);
bool rd_io_image_copy(const RdIoImageView *p_src, const RdIoImage *p_dst, size_t p_pixel_size, size_t p_x, size_t p_y, bool p_nearest);

uint32_t rd_io_padding(uint32_t p_alignment, uint64_t p_position);
bool rd_io_pck_key(const char32_t *p_text, size_t p_length, uint8_t r_key[32]);
// Packed numeric arrays have a 32-bit count and four-byte alignment.
// A null output measures the required size. Negative sizes signal invalid data.
int32_t rd_io_packed_size(const uint8_t *p_src, size_t p_length, size_t p_components, size_t p_width, int32_t *r_count);
int32_t rd_io_packed_encode(const void *p_src, size_t p_count, size_t p_components, size_t p_width, uint8_t *r_dst);
void rd_io_unpack_scalars(const uint8_t *p_src, void *r_dst, size_t p_count, size_t p_wire_width, size_t p_native_width);

uint64_t rd_io_load(const uint8_t *p_src, size_t p_width, bool p_big_endian);
void rd_io_store(uint8_t *r_dst, size_t p_width, bool p_big_endian, uint64_t p_value);
size_t rd_io_asn1_length(size_t p_size, uint8_t r_bytes[5]);
void rd_io_scene_id(uint32_t p_seed, char32_t r_id[5]);
bool rd_io_scene_id_valid(const char32_t *p_text, size_t p_length);
int32_t rd_io_path_access(const char32_t *p_text, size_t p_length, bool p_file);
size_t rd_io_path_root(const char32_t *p_text, size_t p_length);

uint32_t rd_io_block_count(uint64_t p_total, uint32_t p_size);
uint32_t rd_io_block_length(uint64_t p_total, uint32_t p_size, uint32_t p_index);
using RdIoLoadBlock = const uint8_t *(*)(const void *p_context, uint32_t p_index, uint32_t p_length);
int64_t rd_io_compressed_read(uint64_t p_total, uint32_t p_size, uint64_t p_position, uint8_t *r_dst, uint64_t p_requested, RdIoLoadBlock p_load, const void *p_context);

int32_t rd_io_table_size(const uint8_t *p_data, size_t p_len, uint32_t p_offset);
int64_t rd_io_table_entry(const uint8_t *p_data, size_t p_len, uint32_t p_offset, int32_t p_index);
int32_t rd_io_table_find(const uint8_t *p_data, size_t p_len, uint32_t p_offset, uint32_t p_hash, uint32_t p_start, uint32_t *r_key, uint32_t *r_value);

using RdIoNext = int32_t (*)(const void *p_file);
using RdIoBytes = void (*)(void *, const char *, size_t);
void rd_io_read_text(const void *p_file, RdIoNext p_next, bool p_token, RdIoBytes p_emit, void *p_context);
void rd_io_config_section(const char32_t *p_text, size_t p_len, bool p_first, bool p_escape, RdIoEmit p_emit, void *p_context);
void rd_io_config_entry(const char32_t *p_key, size_t p_key_len, const char32_t *p_value, size_t p_value_len, RdIoEmit p_emit, void *p_context);

using RdIoMessage = void (*)(void *, int32_t, const char *, size_t);
void rd_io_mo_messages(const uint8_t *p_text, size_t p_len, bool p_original, RdIoMessage p_emit, void *p_context);
int32_t rd_io_po_quote(const char32_t *p_text, size_t p_len);
using RdIoCompareLocale = int32_t (*)(const void *, const char32_t *, size_t);
int32_t rd_io_remap(const RdIoField *p_entries, size_t p_count, RdIoCompareLocale p_compare, const void *p_context, int32_t *r_length);

// Transport returns bytes transferred, -1 for would-block or -2 for failure.
using RdIoTransfer = int32_t (*)(void *, int32_t p_offset, int32_t p_left);
using RdIoWait = bool (*)(void *);
int32_t rd_io_transfer(void *p_context, int32_t p_length, bool p_blocking, bool p_read, RdIoTransfer p_transfer, RdIoWait p_wait, int32_t *r_count);

using RdIoResize = uint8_t *(*)(void *, size_t p_length);
using RdIoDecode = int32_t (*)(void *, uint8_t *r_bytes, size_t p_space, size_t *r_count);
int32_t rd_io_decompress(int64_t p_limit, int32_t p_chunk, void *p_output, RdIoResize p_resize, void *p_codec, RdIoDecode p_decode);
}
