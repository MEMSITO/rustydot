/**************************************************************************/
/*  input_event_codec_bindings.cpp                                        */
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

#include "core/input/input.h"
#include "core/input/input_event_codec.h"
#include "core/input/input_event_codec_rust.h"

static InputWirePoint wire_point(const Vector2 &p_point) {
	return { float(p_point.x), float(p_point.y) };
}

static Vector2 engine_point(InputWirePoint p_point) {
	return Vector2(p_point.x, p_point.y);
}

static void read_modifiers(InputWireEvent &r_wire, const InputEventWithModifiers &p_event) {
	r_wire.shift = p_event.is_shift_pressed();
	r_wire.ctrl = p_event.is_ctrl_pressed();
	r_wire.alt = p_event.is_alt_pressed();
	r_wire.meta = p_event.is_meta_pressed();
}

static void apply_modifiers(const InputWireEvent &p_wire, InputEventWithModifiers &r_event) {
	r_event.set_shift_pressed(p_wire.shift);
	r_event.set_ctrl_pressed(p_wire.ctrl);
	r_event.set_alt_pressed(p_wire.alt);
	r_event.set_meta_pressed(p_wire.meta);
}

static void encode_packet(const InputWireEvent &p_wire, PackedByteArray &r_data) {
	const size_t size = godot_input_packet_size(p_wire.type);
	ERR_FAIL_COND(r_data.resize(size) != OK);
	ERR_FAIL_COND(!godot_input_encode(&p_wire, r_data.ptrw(), size));
}

void encode_input_event_key(const Ref<InputEventKey> &p_event, PackedByteArray &r_data) {
	InputWireEvent wire{};
	wire.type = InputEventType::KEY;
	read_modifiers(wire, *p_event.ptr());
	wire.echo = p_event->is_echo();
	wire.pressed = p_event->is_pressed();
	wire.logical = uint32_t(p_event->get_keycode());
	wire.physical = uint32_t(p_event->get_physical_keycode());
	wire.label = uint32_t(p_event->get_key_label());
	wire.unicode = p_event->get_unicode();
	wire.location = uint8_t(p_event->get_location());
	encode_packet(wire, r_data);
}

void encode_input_event_mouse_button(const Ref<InputEventMouseButton> &p_event, PackedByteArray &r_data) {
	InputWireEvent wire{};
	wire.type = InputEventType::MOUSE_BUTTON;
	read_modifiers(wire, *p_event.ptr());
	wire.pressed = p_event->is_pressed();
	wire.double_click = p_event->is_double_click();
	wire.index = uint8_t(p_event->get_button_index());
	wire.position = wire_point(p_event->get_position());
	wire.mask = uint8_t(p_event->get_button_mask());
	encode_packet(wire, r_data);
}

void encode_input_event_mouse_motion(const Ref<InputEventMouseMotion> &p_event, PackedByteArray &r_data) {
	InputWireEvent wire{};
	wire.type = InputEventType::MOUSE_MOTION;
	read_modifiers(wire, *p_event.ptr());
	wire.pen_inverted = p_event->get_pen_inverted();
	wire.position = wire_point(p_event->get_position());
	wire.value = p_event->get_pressure();
	wire.tilt = wire_point(p_event->get_tilt());
	wire.relative = wire_point(p_event->get_relative());
	wire.mask = uint8_t(p_event->get_button_mask());
	encode_packet(wire, r_data);
}

void encode_input_event_joypad_button(const Ref<InputEventJoypadButton> &p_event, PackedByteArray &r_data) {
	InputWireEvent wire{};
	wire.type = InputEventType::JOY_BUTTON;
	wire.pressed = p_event->is_pressed();
	wire.device = p_event->get_device();
	wire.index = uint8_t(p_event->get_button_index());
	encode_packet(wire, r_data);
}

void encode_input_event_joypad_motion(const Ref<InputEventJoypadMotion> &p_event, PackedByteArray &r_data) {
	InputWireEvent wire{};
	wire.type = InputEventType::JOY_MOTION;
	wire.device = p_event->get_device();
	wire.index = uint8_t(p_event->get_axis());
	wire.value = p_event->get_axis_value();
	encode_packet(wire, r_data);
}

void encode_input_event_gesture_pan(const Ref<InputEventPanGesture> &p_event, PackedByteArray &r_data) {
	InputWireEvent wire{};
	wire.type = InputEventType::PAN_GESTURE;
	read_modifiers(wire, *p_event.ptr());
	wire.position = wire_point(p_event->get_position());
	wire.relative = wire_point(p_event->get_delta());
	encode_packet(wire, r_data);
}

void encode_input_event_gesture_magnify(const Ref<InputEventMagnifyGesture> &p_event, PackedByteArray &r_data) {
	InputWireEvent wire{};
	wire.type = InputEventType::MAGNIFY_GESTURE;
	read_modifiers(wire, *p_event.ptr());
	wire.position = wire_point(p_event->get_position());
	wire.value = p_event->get_factor();
	encode_packet(wire, r_data);
}

bool encode_input_event(const Ref<InputEvent> &p_event, PackedByteArray &r_data) {
	switch (p_event->get_type()) {
		case InputEventType::KEY:
			encode_input_event_key(p_event, r_data);
			break;
		case InputEventType::MOUSE_BUTTON:
			encode_input_event_mouse_button(p_event, r_data);
			break;
		case InputEventType::MOUSE_MOTION:
			encode_input_event_mouse_motion(p_event, r_data);
			break;
		case InputEventType::JOY_MOTION:
			encode_input_event_joypad_motion(p_event, r_data);
			break;
		case InputEventType::JOY_BUTTON:
			encode_input_event_joypad_button(p_event, r_data);
			break;
		case InputEventType::MAGNIFY_GESTURE:
			encode_input_event_gesture_magnify(p_event, r_data);
			break;
		case InputEventType::PAN_GESTURE:
			encode_input_event_gesture_pan(p_event, r_data);
			break;
		default:
			return false;
	}
	return true;
}

void decode_input_event(const PackedByteArray &p_data, Ref<InputEvent> &r_event) {
	InputWireEvent wire;
	if (!godot_input_decode(p_data.ptr(), p_data.size(), &wire)) {
		WARN_PRINT("Invalid input event packet.");
		return;
	}
	switch (wire.type) {
		case InputEventType::KEY: {
			Ref<InputEventKey> event;
			event.instantiate();
			apply_modifiers(wire, *event.ptr());
			event->set_echo(wire.echo);
			event->set_pressed(wire.pressed);
			event->set_keycode(Key(wire.logical));
			event->set_physical_keycode(Key(wire.physical));
			event->set_key_label(Key(wire.label));
			event->set_unicode(wire.unicode);
			event->set_location(KeyLocation(wire.location));
			r_event = event;
		} break;
		case InputEventType::MOUSE_BUTTON: {
			Ref<InputEventMouseButton> event;
			event.instantiate();
			apply_modifiers(wire, *event.ptr());
			event->set_pressed(wire.pressed);
			event->set_double_click(wire.double_click);
			event->set_button_index(MouseButton(wire.index));
			event->set_position(engine_point(wire.position));
			event->set_global_position(engine_point(wire.position));
			event->set_button_mask(MouseButtonMask(wire.mask));
			r_event = event;
		} break;
		case InputEventType::MOUSE_MOTION: {
			Ref<InputEventMouseMotion> event;
			event.instantiate();
			apply_modifiers(wire, *event.ptr());
			event->set_pen_inverted(wire.pen_inverted);
			event->set_position(engine_point(wire.position));
			event->set_global_position(engine_point(wire.position));
			event->set_pressure(wire.value);
			event->set_tilt(engine_point(wire.tilt));
			event->set_velocity(Input::get_singleton()->get_last_mouse_velocity());
			event->set_screen_velocity(Input::get_singleton()->get_last_mouse_screen_velocity());
			event->set_relative(engine_point(wire.relative));
			event->set_relative_screen_position(engine_point(wire.relative));
			event->set_button_mask(MouseButtonMask(wire.mask));
			r_event = event;
		} break;
		case InputEventType::JOY_BUTTON: {
			Ref<InputEventJoypadButton> event;
			event.instantiate();
			event->set_pressed(wire.pressed);
			event->set_device(wire.device);
			event->set_button_index(JoyButton(wire.index));
			r_event = event;
		} break;
		case InputEventType::JOY_MOTION: {
			Ref<InputEventJoypadMotion> event;
			event.instantiate();
			event->set_device(wire.device);
			event->set_axis(JoyAxis(wire.index));
			event->set_axis_value(wire.value);
			r_event = event;
		} break;
		case InputEventType::PAN_GESTURE: {
			Ref<InputEventPanGesture> event;
			event.instantiate();
			apply_modifiers(wire, *event.ptr());
			event->set_position(engine_point(wire.position));
			event->set_delta(engine_point(wire.relative));
			r_event = event;
		} break;
		case InputEventType::MAGNIFY_GESTURE: {
			Ref<InputEventMagnifyGesture> event;
			event.instantiate();
			apply_modifiers(wire, *event.ptr());
			event->set_position(engine_point(wire.position));
			event->set_factor(wire.value);
			r_event = event;
		} break;
		default:
			ERR_FAIL_MSG("Unexpected decoded input event type.");
	}
}
