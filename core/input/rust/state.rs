//**************************************************************************
//  state.rs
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

use crate::{vector2::Vector2, Real};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct PressedState {
    keys: [BTreeSet<i32>; 3], // Logical, physical, label.
    buttons: BTreeSet<(i32, i32)>,
    axes: BTreeMap<(i32, i32), f32>,
}

#[no_mangle]
extern "C" fn godot_input_state_new() -> *mut PressedState {
    Box::into_raw(Box::default())
}

#[no_mangle]
unsafe extern "C" fn godot_input_state_free(state: *mut PressedState) {
    drop(Box::from_raw(state));
}

#[no_mangle]
extern "C" fn godot_input_keys_update(
    state: &mut PressedState,
    logical: i32,
    physical: i32,
    label: i32,
    pressed: bool,
) {
    for (keys, key) in state.keys.iter_mut().zip([logical, physical, label]) {
        if key != 0 {
            if pressed {
                keys.insert(key);
            } else {
                keys.remove(&key);
            }
        }
    }
}

#[no_mangle]
extern "C" fn godot_input_key_pressed(state: &PressedState, field: i32, key: i32) -> bool {
    state
        .keys
        .get(field as usize)
        .is_some_and(|keys| keys.contains(&key))
}

#[no_mangle]
extern "C" fn godot_input_any_key(state: &PressedState) -> bool {
    !state.keys[0].is_empty()
}

#[no_mangle]
extern "C" fn godot_input_any_joy_button(state: &PressedState) -> bool {
    !state.buttons.is_empty()
}

#[no_mangle]
extern "C" fn godot_input_joy_button(
    state: &mut PressedState,
    device: i32,
    button: i32,
    pressed: bool,
) {
    if pressed {
        state.buttons.insert((device, button));
    } else {
        state.buttons.remove(&(device, button));
    }
}

#[no_mangle]
extern "C" fn godot_input_joy_button_pressed(
    state: &PressedState,
    device: i32,
    button: i32,
) -> bool {
    state.buttons.contains(&(device, button))
}

#[no_mangle]
extern "C" fn godot_input_joy_axis(state: &mut PressedState, device: i32, axis: i32, value: f32) {
    state.axes.insert((device, axis), value);
}

#[no_mangle]
extern "C" fn godot_input_get_joy_axis(state: &PressedState, device: i32, axis: i32) -> f32 {
    state.axes.get(&(device, axis)).copied().unwrap_or(0.0)
}

#[no_mangle]
extern "C" fn godot_input_disconnect(state: &mut PressedState, device: i32) {
    state.buttons.retain(|&(d, _)| d != device);
    state.axes.retain(|&(d, _), _| d != device);
}

#[no_mangle]
extern "C" fn godot_input_release(state: &mut PressedState, include_joypads: bool) {
    for keys in &mut state.keys {
        keys.clear();
    }
    if include_joypads {
        state.buttons.clear();
        state.axes.clear();
    }
}

#[repr(C)]
#[derive(Default)]
struct VelocityState {
    last_tick: u64,
    velocity: Vector2,
    screen_velocity: Vector2,
    accum: Vector2,
    screen_accum: Vector2,
    accum_t: f32,
}

// reset is also called from the C++ constructor before the scalar fields
// have been initialized.
#[no_mangle]
unsafe extern "C" fn godot_input_velocity_reset(state: *mut VelocityState, tick: u64) {
    state.write(VelocityState {
        last_tick: tick,
        ..Default::default()
    });
}

#[no_mangle]
extern "C" fn godot_input_velocity_update(
    state: &mut VelocityState,
    tick: u64,
    delta: &Vector2,
    screen_delta: &Vector2,
) {
    let elapsed = tick.wrapping_sub(state.last_tick) as u32;
    let dt = (f64::from(elapsed) / 1_000_000.0) as f32;
    state.last_tick = tick;
    if dt > 3.0 {
        state.velocity = Vector2::default();
        state.screen_velocity = Vector2::default();
        state.accum_t = 0.0;
        state.accum = *delta;
        state.screen_accum = *screen_delta;
        return;
    }
    state.accum = state.accum + *delta;
    state.screen_accum = state.screen_accum + *screen_delta;
    state.accum_t += dt;
    if state.accum_t >= 0.1 {
        state.velocity = state.accum / Real::from(state.accum_t);
        state.screen_velocity = state.screen_accum / Real::from(state.accum_t);
        state.accum = Vector2::default();
        state.screen_accum = Vector2::default();
        state.accum_t = 0.0;
    }
}

#[no_mangle]
extern "C" fn godot_input_vector(vector: &mut Vector2, deadzone: f32) {
    let length = vector.length() as f32;
    *vector = if length <= deadzone {
        Vector2::default()
    } else if length > 1.0 {
        *vector / Real::from(length)
    } else {
        *vector * Real::from(((length - deadzone) / (1.0 - deadzone)) / length)
    };
}

#[no_mangle]
extern "C" fn godot_input_warp_motion(
    relative: &Vector2,
    position: &Vector2,
    rect: &crate::rect2::Rect2,
    out_relative: &mut Vector2,
    out_position: &mut Vector2,
) -> bool {
    // A relative displacement greater than half the extent is treated as
    // motion from the previous pointer warp.
    fn warp_delta(delta: Real, size: Real) -> Real {
        let margin = if delta >= 0.0 {
            size * 0.5
        } else {
            -size * 0.5
        };
        (delta + margin) % size - margin
    }
    *out_relative = Vector2::new(
        warp_delta(relative.x, rect.size.x),
        warp_delta(relative.y, rect.size.y),
    );
    let local = *position - rect.position;
    let wrapped = local.posmodv(rect.size);
    *out_position = wrapped + rect.position;
    wrapped != local
}
