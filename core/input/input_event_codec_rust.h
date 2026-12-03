/**************************************************************************/
/*  input_event_codec_rust.h                                              */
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

#include "core/input/input_enums.h"

struct InputWirePoint {
	float x, y;
};

// Scalar snapshot of a supported event. Only the fields for its type are used.
// Coordinates on the wire are always floats, including double-precision builds.
struct InputWireEvent {
	InputEventType type;
	int32_t device;
	uint32_t logical, physical, label, unicode;
	InputWirePoint position, tilt, relative;
	float value; // Pressure, axis value or magnification factor.
	uint8_t index, mask, location;
	bool shift, ctrl, alt, meta, echo, pressed, double_click, pen_inverted;
};

extern "C" {
size_t godot_input_packet_size(InputEventType p_type);
bool godot_input_encode(const InputWireEvent *p_event, uint8_t *r_data, size_t p_size);
bool godot_input_decode(const uint8_t *p_data, size_t p_size, InputWireEvent *r_event);
}
