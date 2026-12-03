//**************************************************************************
//  joypad.rs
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

use std::{slice, str};

const BUTTON: i32 = 0;
const AXIS: i32 = 1;
const HAT: i32 = 2;
const UNMAPPED: i32 = 3;
const BUTTON_NAMES: [&str; 26] = [
    "a",
    "b",
    "x",
    "y",
    "back",
    "guide",
    "start",
    "leftstick",
    "rightstick",
    "leftshoulder",
    "rightshoulder",
    "dpup",
    "dpdown",
    "dpleft",
    "dpright",
    "misc1",
    "paddle1",
    "paddle2",
    "paddle3",
    "paddle4",
    "touchpad",
    "misc2",
    "misc3",
    "misc4",
    "misc5",
    "misc6",
];
const AXIS_NAMES: [&str; 6] = [
    "leftx",
    "lefty",
    "rightx",
    "righty",
    "lefttrigger",
    "righttrigger",
];

#[repr(C)]
#[derive(Default)]
struct Binding {
    input_type: i32,
    input_index: i32,
    input_range: i32,
    hat_mask: i32,
    output_type: i32,
    output_index: i32,
    output_range: i32,
    invert: bool,
}

#[repr(C)]
#[derive(Debug)]
struct JoyEvent {
    kind: i32,
    index: i32,
    value: f32,
    range: i32,
}

impl JoyEvent {
    fn unmapped() -> Self {
        Self {
            kind: UNMAPPED,
            index: -1,
            value: 0.0,
            range: 0,
        }
    }
}

#[repr(i32)]
#[derive(Debug, PartialEq)]
enum Status {
    Skip,
    Valid,
    UnknownOutput,
    InvalidOutput,
    InvalidInput,
    InvalidHat,
}

fn split_range(s: &str) -> (i32, &str) {
    if let Some(tail) = s.strip_prefix('+') {
        (1, tail)
    } else if let Some(tail) = s.strip_prefix('-') {
        (-1, tail)
    } else {
        (0, s)
    }
}

// Mapping indices historically use String::to_int: skip non-digits, stop at a
// decimal point, and toggle the sign on a minus preceding the first nonzero digit.
fn index(s: &str) -> i32 {
    let mut value = 0i64;
    let mut negative = false;
    for c in s.bytes() {
        match c {
            b'.' => break,
            b'-' if value == 0 => negative = !negative,
            b'0'..=b'9' => {
                let digit = i64::from(c - b'0');
                value =
                    value
                        .saturating_mul(10)
                        .saturating_add(if negative { -digit } else { digit });
            }
            _ => {}
        }
    }
    value as i32
}

fn parse(entry: &str) -> Result<Binding, Status> {
    let mut fields = entry.split(':');
    let output = fields.next().unwrap_or_default().replace(' ', "");
    let input = fields.next().unwrap_or_default().replace(' ', "");
    if output.is_empty()
        || input.chars().count() < 2
        || matches!(output.as_str(), "platform" | "hint")
    {
        return Err(Status::Skip);
    }
    let (output_range, name) = split_range(&output);
    if name.is_empty() {
        return Err(Status::InvalidOutput);
    }
    let (output_type, output_index) = if let Some(i) = BUTTON_NAMES.iter().position(|&n| n == name)
    {
        (BUTTON, i)
    } else if let Some(i) = AXIS_NAMES.iter().position(|&n| n == name) {
        (AXIS, i)
    } else {
        return Err(Status::UnknownOutput);
    };

    let (input_range, input) = split_range(&input);
    let invert = input.ends_with('~');
    let input = input.strip_suffix('~').unwrap_or(input);
    let mut binding = Binding {
        output_type,
        output_index: output_index as i32,
        output_range,
        input_range,
        invert,
        ..Default::default()
    };
    if let Some(id) = input.strip_prefix('b') {
        binding.input_type = BUTTON;
        binding.input_index = index(id);
    } else if let Some(id) = input.strip_prefix('a') {
        binding.input_type = AXIS;
        binding.input_index = index(id);
    } else if let Some(hat) = input.strip_prefix('h') {
        let (id, mask) = hat.split_once('.').ok_or(Status::InvalidHat)?;
        if id.chars().count() != 1 || mask.chars().count() != 1 {
            return Err(Status::InvalidHat);
        }
        binding.input_type = HAT;
        binding.input_index = index(id);
        binding.hat_mask = index(mask);
    } else {
        return Err(Status::InvalidInput);
    }
    Ok(binding)
}

#[no_mangle]
unsafe extern "C" fn godot_input_parse_binding(
    entry: *const u8,
    len: usize,
    out: *mut Binding,
) -> Status {
    if len == 0 {
        return Status::Skip;
    }
    let Ok(entry) = str::from_utf8(slice::from_raw_parts(entry, len)) else {
        return Status::InvalidInput;
    };
    match parse(entry) {
        Ok(binding) => {
            out.write(binding);
            Status::Valid
        }
        Err(status) => status,
    }
}

impl Binding {
    fn event(&self, value: f32) -> JoyEvent {
        JoyEvent {
            kind: self.output_type,
            index: self.output_index,
            value,
            range: self.output_range,
        }
    }

    fn digital_event(&self) -> JoyEvent {
        self.event(if self.output_type == BUTTON {
            0.0
        } else if self.output_range < 0 {
            -1.0
        } else {
            1.0
        })
    }

    fn axis_event(&self, raw: f32) -> Option<JoyEvent> {
        let value = if self.invert { -raw } else { raw };
        let positive = match self.input_range {
            1 if value >= 0.0 => value,
            -1 if value < 0.0 => value + 1.0,
            0 => (value + 1.0) / 2.0,
            _ => return None,
        };
        let mapped = if self.output_type == BUTTON {
            match self.input_range {
                1 => positive,
                -1 => 1.0 - positive,
                _ => positive * 2.0 - 1.0,
            }
        } else if self.input_range == self.output_range {
            value
        } else {
            match self.output_range {
                1 => positive,
                -1 => positive - 1.0,
                _ => positive * 2.0 - 1.0,
            }
        };
        Some(self.event(mapped))
    }
}

// Vector::ptr() may be null for an empty mapping.
unsafe fn bindings<'a>(ptr: *const Binding, count: usize) -> &'a [Binding] {
    if count == 0 {
        &[]
    } else {
        slice::from_raw_parts(ptr, count)
    }
}

#[no_mangle]
unsafe extern "C" fn godot_input_map_button(
    ptr: *const Binding,
    count: usize,
    button: i32,
) -> JoyEvent {
    bindings(ptr, count)
        .iter()
        .find(|b| b.input_type == BUTTON && b.input_index == button)
        .map_or_else(JoyEvent::unmapped, Binding::digital_event)
}

#[no_mangle]
unsafe extern "C" fn godot_input_map_axis(
    ptr: *const Binding,
    count: usize,
    axis: i32,
    raw: f32,
) -> JoyEvent {
    bindings(ptr, count)
        .iter()
        .filter(|b| b.input_type == AXIS && b.input_index == axis)
        .find_map(|b| b.axis_event(raw))
        .unwrap_or_else(JoyEvent::unmapped)
}

#[no_mangle]
unsafe extern "C" fn godot_input_map_hat(
    ptr: *const Binding,
    count: usize,
    directions: &mut [JoyEvent; 4],
) -> bool {
    let mut valid = true;
    for binding in bindings(ptr, count)
        .iter()
        .filter(|b| b.input_type == HAT && b.input_index == 0)
    {
        let direction = match binding.hat_mask {
            1 => 0,
            2 => 1,
            4 => 2,
            8 => 3,
            _ => {
                valid = false;
                continue;
            }
        };
        directions[direction] = binding.digital_event();
    }
    valid
}

// The bridge removes entries from the back, leaving old indices in descending order.
#[no_mangle]
unsafe extern "C" fn godot_input_remap_index(
    index: i32,
    removed: *const i32,
    count: usize,
    fallback: i32,
) -> i32 {
    if count == 0 {
        return index;
    }
    let removed = slice::from_raw_parts(removed, count);
    match removed.binary_search_by(|entry| index.cmp(entry)) {
        Ok(_) => fallback,
        Err(i) => index - (count - i) as i32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_axes_select_first_applicable_binding() {
        let bindings = [
            parse("dpup:-a1").unwrap(),
            parse("dpdown:+a1").unwrap(),
            parse("a:a1").unwrap(),
        ];
        for (raw, index, strength) in [(-0.75, 11, 0.75), (0.5, 12, 0.5), (0.0, 12, 0.0)] {
            let event = unsafe { godot_input_map_axis(bindings.as_ptr(), 3, 1, raw) };
            assert_eq!((event.index, event.value), (index, strength));
        }
        let binding = parse(" +lefttrigger : a2~ ").unwrap();
        assert_eq!(binding.axis_event(-0.5).unwrap().value, 0.75);
        assert!(matches!(parse("a:h0.12"), Err(Status::InvalidHat)));
        assert!(matches!(parse("platform:Linux"), Err(Status::Skip)));
    }
}
