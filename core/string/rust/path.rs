//**************************************************************************
//  path.rs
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

use super::{input, Output};
use std::ffi::c_void;

const SLASH: u32 = b'/' as u32;
const BACKSLASH: u32 = b'\\' as u32;
const COLON: u32 = b':' as u32;
const DOT: u32 = b'.' as u32;

fn separator(c: u32) -> bool {
    c == SLASH || c == BACKSLASH
}

fn absolute(text: &[u32]) -> bool {
    text.first().is_some_and(|&c| separator(c))
        || text.windows(2).any(|w| w[0] == COLON && separator(w[1]))
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_absolute_path(src: *const u32, len: usize) -> bool {
    absolute(input(src, len))
}

fn drive_len(text: &[u32]) -> usize {
    if let Some(end) = text.windows(3).position(|w| w == [COLON, SLASH, SLASH]) {
        if end > 0
            && text[..end]
                .iter()
                .all(|&c| c < 128 && (c as u8).is_ascii_alphanumeric())
        {
            return end + 3;
        }
    }
    if text.first().is_some_and(|&c| separator(c)) {
        return if text.get(1) == text.first() { 2 } else { 1 };
    }
    if let Some(slash) = text.iter().position(|&c| c == SLASH) {
        let drive = text
            .windows(2)
            .position(|w| w == [COLON, SLASH])
            .or_else(|| text.windows(2).position(|w| w == [COLON, BACKSLASH]));
        if let Some(end) = drive.filter(|&p| p < slash) {
            return end + 2;
        }
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_simplify_path(
    src: *const u32,
    len: usize,
    output: Output,
    context: *mut c_void,
) {
    let text = input(src, len);
    let prefix = drive_len(text);
    // res:// permits traversal above the resource root for importer compatibility.
    let rooted = absolute(text)
        && !text
            .iter()
            .copied()
            .take(6)
            .eq(b"res://".iter().copied().map(u32::from));
    let mut parts: Vec<&[u32]> = Vec::new();
    for part in text[prefix..].split(|&c| separator(c)) {
        if part.is_empty() || part == [DOT] {
            continue;
        }
        if part == [DOT, DOT] {
            if parts.last().is_some_and(|&prev| prev != [DOT, DOT]) {
                parts.pop();
                continue;
            }
            if rooted && parts.is_empty() {
                continue;
            }
        }
        parts.push(part);
    }
    let size =
        prefix + parts.iter().map(|p| p.len()).sum::<usize>() + parts.len().saturating_sub(1);
    let mut dst = output(context, size);
    if dst.is_null() {
        return;
    }
    std::ptr::copy_nonoverlapping(text.as_ptr(), dst, prefix);
    dst = dst.add(prefix);
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            dst.write(SLASH);
            dst = dst.add(1);
        }
        std::ptr::copy_nonoverlapping(part.as_ptr(), dst, part.len());
        dst = dst.add(part.len());
    }
}

#[no_mangle]
pub unsafe extern "C" fn rd_node_path_parse(
    src: *const u32,
    len: usize,
    part: extern "C" fn(*mut c_void, i32, i32, bool),
    context: *mut c_void,
) -> bool {
    let text = input(src, len);
    let names_end = text.iter().position(|&c| c == COLON).unwrap_or(len);
    let mut start = 0;
    for name in text[..names_end].split(|&c| c == SLASH || c == 0) {
        if !name.is_empty() {
            part(context, start as i32, name.len() as i32, false);
        }
        start += name.len() + 1;
    }
    if names_end < len {
        start = names_end + 1;
        for subname in text[start..].split(|&c| c == COLON || c == 0) {
            if !subname.is_empty() {
                part(context, start as i32, subname.len() as i32, true);
            } else if start < len && text[start] != 0 {
                return false;
            }
            start += subname.len() + 1;
        }
    }
    true
}

#[repr(C)]
#[derive(Default)]
pub struct UrlParts {
    scheme: super::StringRange,
    host: super::StringRange,
    path: super::StringRange,
    fragment: super::StringRange,
    port: super::StringRange,
}

fn range(start: usize, end: usize) -> super::StringRange {
    super::StringRange {
        start: start as i32,
        len: (end - start) as i32,
    }
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_parse_url(
    src: *const u32,
    len: usize,
    parts: &mut UrlParts,
) -> bool {
    let text = input(src, len);
    *parts = UrlParts::default();
    parts.port.start = -1; // Distinguish an absent port from a trailing colon.
    let mut start = 0;
    if let Some(i) = text.windows(3).position(|s| s == [COLON, SLASH, SLASH]) {
        if text[..i].iter().all(|&c| {
            u8::try_from(c)
                .is_ok_and(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
        }) {
            start = i + 3;
            parts.scheme = range(0, start);
        }
    }
    let mut end = len;
    if let Some(i) = text[start..].iter().position(|&c| c == u32::from(b'#')) {
        end = start + i;
        parts.fragment = range(end + 1, len);
    }
    if let Some(i) = text[start..end].iter().position(|&c| c == SLASH) {
        parts.path = range(start + i, end);
        end = start + i;
    }
    if let Some(i) = text[start..end].iter().position(|&c| c == u32::from(b'@')) {
        start += i + 1;
    }
    let authority = &text[start..end];
    let suffix = if authority.first() == Some(&u32::from(b'[')) {
        let Some(i) = authority.iter().rposition(|&c| c == u32::from(b']')) else {
            return false;
        };
        parts.host = range(start + 1, start + i);
        start + i + 1
    } else {
        let mut colons = authority.iter().enumerate().filter(|(_, c)| **c == COLON);
        let host_end = colons.next().map_or(end, |(i, _)| start + i);
        if colons.next().is_some() {
            return false;
        }
        parts.host = range(start, host_end);
        host_end
    };
    if parts.host.len == 0 {
        return false;
    }
    if suffix < end && text[suffix] == COLON {
        parts.port = range(suffix + 1, end);
    }
    true
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_base_dir_len(src: *const u32, len: usize) -> usize {
    let text = input(src, len);
    // Preserve a scheme, drive, UNC share or Unix root as an indivisible prefix.
    let prefix = if let Some(i) = text.windows(3).position(|w| w == [COLON, SLASH, SLASH]) {
        i + 3
    } else if let Some(i) = text
        .windows(2)
        .position(|w| w == [COLON, SLASH])
        .or_else(|| text.windows(2).position(|w| w == [COLON, BACKSLASH]))
    {
        i + 2
    } else if text.starts_with(&[SLASH, SLASH]) || text.starts_with(&[BACKSLASH, BACKSLASH]) {
        let next_separator = |from: usize| {
            text[from..]
                .iter()
                .position(|&c| c == SLASH)
                .or_else(|| text[from..].iter().position(|&c| c == BACKSLASH))
                .map(|p| from + p + 1)
        };
        let share = next_separator(2).unwrap_or(0);
        next_separator(share).unwrap_or(usize::from(text[0] == SLASH))
    } else {
        usize::from(text.first() == Some(&SLASH))
    };
    prefix
        + text[prefix..]
            .iter()
            .rposition(|&c| separator(c))
            .unwrap_or(0)
}
