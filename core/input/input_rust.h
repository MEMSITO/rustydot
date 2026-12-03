/**************************************************************************/
/*  input_rust.h                                                          */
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
#include "core/input/input_state.h"
#include "core/os/keyboard.h"

struct Rect2;

enum class InputKeyField : int32_t {
	LOGICAL,
	PHYSICAL,
	LABEL,
};

struct InputKeyIdentity {
	Key logical, physical, label;
	KeyLocation location;
};

struct InputFrame {
	uint64_t physics, process;
};

struct InputActionSample {
	float strength, raw_strength;
	bool pressed, joypad;
};

struct InputBuiltinEvent {
	InputEventType type;
	int32_t code;
	float value;
};
enum class InputBindingStatus : int32_t {
	SKIP,
	VALID,
	UNKNOWN_OUTPUT,
	INVALID_OUTPUT,
	INVALID_INPUT,
	INVALID_HAT,
};

extern "C" {
void godot_input_builtins(void *p_cache, void (*p_add)(void *, const char *, const InputBuiltinEvent *, size_t));
int32_t godot_shortcut_find(const void *p_context, int32_t p_count, bool (*p_test)(const void *, int32_t));
bool godot_shortcut_equal(const void *p_left, int32_t p_left_count, const void *p_right, int32_t p_right_count, bool (*p_match)(const void *, const void *, int32_t));
RustInputAction *godot_input_action_new();
void godot_input_action_free(RustInputAction *p_state);
void godot_input_action_event(RustInputAction *p_state, int32_t p_device, size_t p_index, size_t p_count, const InputActionSample *p_sample, bool p_exact, uint64_t p_id, InputFrame p_frame);
void godot_input_action_press(RustInputAction *p_state, float p_strength, size_t p_count, InputFrame p_frame);
void godot_input_action_release(RustInputAction *p_state, InputFrame p_frame);
void godot_input_action_disconnect(RustInputAction *p_state, int32_t p_device, size_t p_count);
bool godot_input_action_pressed(const RustInputAction *p_state, bool p_exact);
float godot_input_action_strength(const RustInputAction *p_state, bool p_exact, bool p_raw);
bool godot_input_action_just_changed(const RustInputAction *p_state, bool p_press, bool p_exact, bool p_legacy, uint64_t p_event_id, bool p_physics, uint64_t p_frame);
bool godot_input_should_release(const RustInputAction *p_state, bool p_include_joypads, size_t p_count);
RustInputState *godot_input_state_new();
void godot_input_state_free(RustInputState *p_state);
void godot_input_keys_update(RustInputState *p_state, Key p_logical, Key p_physical, Key p_label, bool p_pressed);
bool godot_input_key_pressed(const RustInputState *p_state, InputKeyField p_field, Key p_key);
bool godot_input_any_key(const RustInputState *p_state);
bool godot_input_any_joy_button(const RustInputState *p_state);
void godot_input_joy_button(RustInputState *p_state, int32_t p_device, JoyButton p_button, bool p_pressed);
bool godot_input_joy_button_pressed(const RustInputState *p_state, int32_t p_device, JoyButton p_button);
void godot_input_joy_axis(RustInputState *p_state, int32_t p_device, JoyAxis p_axis, float p_value);
float godot_input_get_joy_axis(const RustInputState *p_state, int32_t p_device, JoyAxis p_axis);
void godot_input_disconnect(RustInputState *p_state, int32_t p_device);
void godot_input_release(RustInputState *p_state, bool p_include_joypads);
void godot_input_velocity_update(InputVelocityState *p_state, uint64_t p_tick, const Vector2 *p_delta, const Vector2 *p_screen_delta);
void godot_input_velocity_reset(InputVelocityState *p_state, uint64_t p_tick);
bool godot_input_warp_motion(const Vector2 *p_relative, const Vector2 *p_position, const Rect2 *p_rect, Vector2 *r_relative, Vector2 *r_position);
int32_t godot_input_remap_index(int32_t p_index, const int32_t *p_removed, size_t p_count, int32_t p_fallback);
void godot_input_vector(Vector2 *r_vector, float p_deadzone);

bool godot_input_key_match(const InputKeyIdentity *p_binding, const InputKeyIdentity *p_event);
bool godot_input_modifiers_match(uint32_t p_binding, uint32_t p_event, bool p_pressed, bool p_exact);
bool godot_input_axis_match(float p_binding, float p_value, bool p_exact);
void godot_input_axis_strength(float p_binding, float p_value, float p_deadzone, bool *r_pressed, float *r_strength, float *r_raw_strength);
void godot_input_action_status(bool p_pressed, float p_strength, bool *r_pressed, float *r_strength, float *r_raw_strength);

InputBindingStatus godot_input_parse_binding(const char *p_entry, size_t p_length, InputJoyBinding *r_binding);
InputJoyEvent godot_input_map_button(const InputJoyBinding *p_bindings, size_t p_count, JoyButton p_button);
InputJoyEvent godot_input_map_axis(const InputJoyBinding *p_bindings, size_t p_count, JoyAxis p_axis, float p_value);
bool godot_input_map_hat(const InputJoyBinding *p_bindings, size_t p_count, InputJoyEvent *r_directions);
}
