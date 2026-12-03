//**************************************************************************
//  events.rs
//**************************************************************************
//                         This file is part of:
//                             RUSTYDOT ENGINE
//                        https://godotengine.org
//**************************************************************************
// Copyright (c) 2026-present Rustydot Engine contributors
//                                          (see RUSTYDOT_AUTHORS.md)
// Copyright (c) 2014-present Godot Engine contributors (see AUTHORS.md).
// Copyright (c) 2007-2014 Juan Linietsky, Ariel Manzur.
//
// Permission is hereby granted, free of charge, to any person obtaining
// a copy of this software and associated documentation files (the
// "Software"), to deal in the Software without restriction, including
// without limitation the rights to use, copy, modify, merge, publish,
// distribute, sublicense, and/or sell copies of the Software, and to
// permit persons to whom the Software is furnished to do so, subject to
// the following conditions:
//
// The above copyright notice and this permission notice shall be
// included in all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
// EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
// MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
// IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
// CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
// TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
// SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
//**************************************************************************

#[repr(C)]
struct KeyIdentity {
    logical: i32,
    physical: i32,
    label: i32,
    location: i32,
}

#[no_mangle]
extern "C" fn godot_input_key_match(binding: &KeyIdentity, event: &KeyIdentity) -> bool {
    if binding.logical != 0 {
        binding.logical == event.logical
    } else if binding.physical != 0 {
        binding.physical == event.physical
            && (binding.location == 0 || binding.location == event.location)
    } else {
        binding.label != 0 && binding.label == event.label
    }
}

#[no_mangle]
extern "C" fn godot_input_modifiers_match(
    binding: u32,
    event: u32,
    pressed: bool,
    exact: bool,
) -> bool {
    if exact {
        binding == event
    } else {
        !pressed || binding & event == binding
    }
}

#[no_mangle]
extern "C" fn godot_input_axis_match(binding: f32, value: f32, exact: bool) -> bool {
    !exact || (binding < 0.0) == (value < 0.0)
}

unsafe fn write_status(
    pressed: bool,
    strength: f32,
    raw: f32,
    out_pressed: *mut bool,
    out_strength: *mut f32,
    out_raw: *mut f32,
) {
    if !out_pressed.is_null() {
        out_pressed.write(pressed);
    }
    if !out_strength.is_null() {
        out_strength.write(strength);
    }
    if !out_raw.is_null() {
        out_raw.write(raw);
    }
}

#[no_mangle]
unsafe extern "C" fn godot_input_action_status(
    pressed: bool,
    value: f32,
    out_pressed: *mut bool,
    out_strength: *mut f32,
    out_raw: *mut f32,
) {
    let strength = if pressed { value } else { 0.0 };
    write_status(
        pressed,
        strength,
        strength,
        out_pressed,
        out_strength,
        out_raw,
    );
}

#[no_mangle]
unsafe extern "C" fn godot_input_axis_strength(
    binding: f32,
    value: f32,
    deadzone: f32,
    out_pressed: *mut bool,
    out_strength: *mut f32,
    out_raw: *mut f32,
) {
    let same_direction = value == 0.0 || (binding < 0.0) == (value < 0.0);
    let raw = if same_direction { value.abs() } else { 0.0 };
    let pressed = same_direction && raw >= deadzone;
    let strength = if !pressed {
        0.0
    } else if deadzone == 1.0 {
        1.0
    } else {
        ((raw - deadzone) / (1.0 - deadzone)).clamp(0.0, 1.0)
    };
    write_status(pressed, strength, raw, out_pressed, out_strength, out_raw);
}
