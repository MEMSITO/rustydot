//**************************************************************************
//  keyboard.rs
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

use std::ffi::{c_char, CStr};
use std::slice;

#[repr(C)]
struct KeyName {
    code: i32,
    text: *const c_char,
}

// These values are part of the public Key and KeyModifierMask enums.
const SPECIAL: i32 = 1 << 22;
const SHIFT: i32 = SPECIAL | 0x15;
const CTRL: i32 = SPECIAL | 0x16;
const META: i32 = SPECIAL | 0x17;
const ALT: i32 = SPECIAL | 0x18;
const CMD_OR_CTRL_MASK: i32 = 1 << 24;
const MODIFIERS: [(i32, i32); 4] = [
    (CTRL, 1 << 28),
    (ALT, 1 << 26),
    (SHIFT, 1 << 25),
    (META, 1 << 27),
];

#[no_mangle]
extern "C" fn godot_key_has_unicode(code: i32) -> bool {
    !matches!(code.wrapping_sub(SPECIAL), 0x01..=0x3e | 0x42..=0x43 | 0x45 | 0x48..=0x4e | 0x54..=0x73)
}

#[no_mangle]
extern "C" fn godot_key_parts(code: i32, prefer_meta: bool, out: &mut [i32; 6]) -> usize {
    let mut count = 0;
    for (key, mask) in MODIFIERS {
        if code & CMD_OR_CTRL_MASK != 0 && key == if prefer_meta { META } else { CTRL } {
            out[count] = key;
            count += 1;
        }
        if code & mask != 0 {
            out[count] = key;
            count += 1;
        }
    }
    let base = code & ((1 << 23) - 1);
    if base != 0 {
        out[count] = base;
        count += 1;
    }
    count
}

unsafe fn name_matches(upper: &[u32], entry: &KeyName) -> bool {
    let name = CStr::from_ptr(entry.text).to_bytes();
    upper.len() == name.len()
        && upper
            .iter()
            .zip(name)
            .all(|(&a, b)| a == u32::from(b.to_ascii_uppercase()))
}

// C++ owns the static table so the codes and platform aliases come directly
// from the engine enum. Godot supplies the same Unicode case mapping as String.
#[no_mangle]
unsafe extern "C" fn godot_key_parse(
    upper: *const u32,
    len: usize,
    table: *const KeyName,
    count: usize,
) -> i32 {
    let table = slice::from_raw_parts(table, count);
    let mut parts = slice::from_raw_parts(upper, len).rsplit(|&c| c == u32::from(b'+'));
    let base = parts.next().unwrap_or_default();
    let mut result = table
        .iter()
        .find(|e| name_matches(base, e))
        .map_or(0, |e| e.code);
    for part in parts {
        for (key, mask) in MODIFIERS {
            if table
                .iter()
                .find(|e| e.code == key)
                .is_some_and(|e| name_matches(part, e))
            {
                result |= mask;
                break;
            }
        }
    }
    result
}
