//**************************************************************************
//  actions.rs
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

// Input::MAX_EVENT includes the slot reserved for InputEventAction.
const MAX_EVENTS: usize = 32;

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct Sample {
    strength: f32,
    raw_strength: f32,
    pressed: bool,
    joypad: bool,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct Frame {
    physics: u64,
    process: u64,
}

struct Transition {
    frame: Frame,
    event: u64,
}

impl Default for Transition {
    fn default() -> Self {
        Self {
            frame: Frame {
                physics: u64::MAX,
                process: u64::MAX,
            },
            event: 0,
        }
    }
}

impl Transition {
    fn record(&mut self, frame: Frame, event: u64) {
        // A change received during a physics tick is visible on the next tick.
        self.frame = Frame {
            physics: frame.physics.wrapping_add(1),
            process: frame.process,
        };
        self.event = event;
    }
}

#[derive(Default)]
struct Action {
    // Preserve device insertion order when folding floating-point strengths.
    devices: Vec<(i32, [Sample; MAX_EVENTS])>,
    api_strength: Option<f32>,
    cache: Sample,
    exact: bool,
    press: Transition,
    release: Transition,
}

impl Action {
    fn samples(&self, count: usize) -> impl Iterator<Item = &Sample> {
        self.devices
            .iter()
            .flat_map(move |(_, samples)| &samples[..count.min(MAX_EVENTS)])
    }

    fn update_cache(&mut self, count: usize) {
        // Engine MAX chooses the right operand on ties or unordered values.
        fn maximum(left: f32, right: f32) -> f32 {
            if left > right {
                left
            } else {
                right
            }
        }
        let mut cache = Sample::default();
        for sample in self.samples(count) {
            cache.pressed |= sample.pressed;
            cache.strength = maximum(cache.strength, sample.strength);
            cache.raw_strength = maximum(cache.raw_strength, sample.raw_strength);
        }
        if let Some(strength) = self.api_strength {
            cache.pressed = true;
            cache.strength = maximum(cache.strength, strength);
            cache.raw_strength = maximum(cache.raw_strength, strength);
        }
        self.cache = cache;
    }
}

#[no_mangle]
extern "C" fn godot_input_action_new() -> *mut Action {
    Box::into_raw(Box::new(Action {
        exact: true,
        ..Default::default()
    }))
}

#[no_mangle]
unsafe extern "C" fn godot_input_action_free(state: *mut Action) {
    drop(Box::from_raw(state));
}

#[no_mangle]
extern "C" fn godot_input_action_event(
    state: &mut Action,
    device: i32,
    index: usize,
    count: usize,
    sample: &Sample,
    exact: bool,
    event: u64,
    frame: Frame,
) {
    if index >= MAX_EVENTS {
        return;
    }
    if let Some((_, samples)) = state.devices.iter_mut().find(|(id, _)| *id == device) {
        samples[index] = *sample;
    } else {
        let mut samples = [Sample::default(); MAX_EVENTS];
        samples[index] = *sample;
        state.devices.push((device, samples));
    }
    if !sample.pressed {
        state.api_strength = None;
    }
    state.exact = exact;
    let was_pressed = state.cache.pressed;
    state.update_cache(count);
    match (was_pressed, state.cache.pressed) {
        (false, true) => state.press.record(frame, event),
        (true, false) => state.release.record(frame, event),
        _ => {}
    }
}

#[no_mangle]
extern "C" fn godot_input_action_press(
    state: &mut Action,
    strength: f32,
    count: usize,
    frame: Frame,
) {
    if !state.cache.pressed {
        state.press.record(frame, 0);
    }
    state.exact = true;
    state.api_strength = Some(strength.clamp(0.0, 1.0));
    state.update_cache(count);
}

#[no_mangle]
extern "C" fn godot_input_action_release(state: &mut Action, frame: Frame) {
    state.devices.clear();
    state.cache = Sample::default();
    state.exact = true;
    state.api_strength = None;
    state.release.record(frame, 0);
}

#[no_mangle]
extern "C" fn godot_input_action_disconnect(state: &mut Action, device: i32, count: usize) {
    if let Some(i) = state.devices.iter().position(|(id, _)| *id == device) {
        state.devices.remove(i);
        state.update_cache(count);
    }
}

#[no_mangle]
extern "C" fn godot_input_action_pressed(state: &Action, exact: bool) -> bool {
    (!exact || state.exact) && state.cache.pressed
}

#[no_mangle]
extern "C" fn godot_input_action_strength(state: &Action, exact: bool, raw: bool) -> f32 {
    if exact && !state.exact {
        0.0
    } else if raw {
        state.cache.raw_strength
    } else {
        state.cache.strength
    }
}

#[no_mangle]
extern "C" fn godot_input_action_just_changed(
    state: &Action,
    press: bool,
    exact: bool,
    legacy: bool,
    event: u64,
    physics: bool,
    frame: u64,
) -> bool {
    if (exact && !state.exact) || (legacy && state.cache.pressed != press) {
        return false;
    }
    let transition = if press { &state.press } else { &state.release };
    let recorded = if physics {
        transition.frame.physics
    } else {
        transition.frame.process
    };
    frame == recorded && (event == 0 || transition.event == event)
}

#[no_mangle]
extern "C" fn godot_input_should_release(
    state: &Action,
    include_joypads: bool,
    count: usize,
) -> bool {
    state.cache.pressed
        && (include_joypads || state.samples(count).any(|s| !s.joypad && s.strength > 0.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn changes_follow_frames_and_surviving_devices() {
        let mut state = Action::default();
        let frame = Frame {
            physics: 9,
            process: 20,
        };
        let sample = Sample {
            strength: 0.6,
            raw_strength: 0.8,
            pressed: true,
            joypad: true,
        };
        godot_input_action_event(&mut state, 0, 31, 33, &sample, false, 42, frame);
        assert!(!godot_input_action_pressed(&state, true));
        assert!(godot_input_action_just_changed(
            &state, true, false, false, 42, true, 10
        ));
        assert!(!godot_input_action_just_changed(
            &state, true, false, false, 41, false, 20
        ));
        assert!(!godot_input_should_release(&state, false, 33));
        godot_input_action_press(&mut state, 0.5, 33, frame);
        assert_eq!(godot_input_action_strength(&state, true, true), 0.8);
        godot_input_action_disconnect(&mut state, 0, 33);
        assert_eq!(godot_input_action_strength(&state, true, true), 0.5);
        godot_input_action_release(&mut state, frame);
        assert!(godot_input_action_just_changed(
            &state, true, false, false, 42, false, 20
        ));
        assert!(!godot_input_action_just_changed(
            &state, true, false, true, 42, false, 20
        ));
    }
}
