//**************************************************************************
//  mod.rs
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

mod benchmark;
mod calendar;
mod debug_id;
mod features;
mod keyboard;
mod memory;
mod midi;
mod mutex;
mod thread;

use crate::{rect2::Rect2, vector2::Vector2, Real};
use std::slice;

#[no_mangle]
extern "C" fn godot_os_boot_rect(w: Real, h: Real, image_w: Real, image_h: Real, out: &mut Rect2) {
    *out = if w > h {
        let width = image_w * h / image_h;
        Rect2::new(Vector2::new((w - width) / 2.0, 0.0), Vector2::new(width, h))
    } else {
        let height = image_h * w / image_w;
        Rect2::new(
            Vector2::new(0.0, (h - height) / 2.0),
            Vector2::new(w, height),
        )
    };
}

#[no_mangle]
extern "C" fn godot_os_dynamic_delay(idle_usec: i32, max_fps: i32) -> u64 {
    let idle = idle_usec as u64;
    if max_fps > 0 {
        idle.max((1_000_000 / max_fps) as u64)
    } else {
        idle
    }
}

#[no_mangle]
extern "C" fn godot_os_adjust_frame_target(target: u64, now: u64, delay: u64) -> u64 {
    target
        .max(now.wrapping_sub(delay))
        .min(now.wrapping_add(delay))
}

// The caller provides nonoverlapping UTF-32 buffers. The output has room
// for max(input length, 7) code units (".." becomes "twodots").
#[no_mangle]
unsafe extern "C" fn godot_os_safe_dir_name(
    input: *const u32,
    len: usize,
    allow_paths: bool,
    out: *mut u32,
) -> usize {
    let input = slice::from_raw_parts(input, len);
    let first = input.iter().position(|&c| c > 32).unwrap_or(len);
    let end = input.iter().rposition(|&c| c > 32).map_or(first, |i| i + 1);
    let name = &input[first..end];
    const DOT: u32 = b'.' as u32;
    const DASH: u32 = b'-' as u32;
    const SLASH: u32 = b'/' as u32;
    const BACKSLASH: u32 = b'\\' as u32;
    let dot_name = match name {
        [DOT] if !allow_paths => "dot",
        [DOT, DOT] if !allow_paths => "twodots",
        _ => "",
    };
    if !dot_name.is_empty() {
        for (i, c) in dot_name.bytes().enumerate() {
            out.add(i).write(u32::from(c));
        }
        return dot_name.len();
    }

    let mut written = 0;
    let mut trimmed_len = 0;
    let mut chars = name.iter().copied().peekable();
    while let Some(c) = chars.next() {
        let value = match c {
            SLASH | BACKSLASH if allow_paths => {
                chars.next_if(|next| matches!(*next, SLASH | BACKSLASH));
                SLASH
            }
            DOT if allow_paths && chars.next_if_eq(&DOT).is_some() => DASH,
            SLASH | BACKSLASH => DASH,
            _ if matches!(
                char::from_u32(c),
                Some('"' | '*' | ':' | '<' | '>' | '?' | '|')
            ) =>
            {
                DASH
            }
            _ => c,
        };
        out.add(written).write(value);
        written += 1;
        if value != DOT {
            trimmed_len = written;
        }
    }
    trimmed_len
}
