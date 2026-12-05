//**************************************************************************
//  edit.rs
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

use super::{
    input,
    search::{find, widen_key},
    write_output, Output,
};
use std::ffi::{c_char, c_void};

fn occurrences<'a, T: Copy>(
    text: &'a [u32],
    key: &'a [T],
    from: i32,
    nocase: bool,
    first: bool,
    convert: impl Fn(T) -> u32 + 'a,
) -> impl Iterator<Item = usize> + 'a {
    let mut next = find(text, key, from, false, &convert, nocase);
    std::iter::from_fn(move || {
        let index = next?;
        next = if first {
            None
        } else {
            find(
                text,
                key,
                (index + key.len()) as i32,
                false,
                &convert,
                nocase,
            )
        };
        Some(index)
    })
}

unsafe fn replace(
    text: &[u32],
    key_len: usize,
    positions: impl Iterator<Item = usize>,
    with_len: usize,
    output: Output,
    context: *mut c_void,
    mut write_replacement: impl FnMut(*mut u32),
) -> bool {
    let found: Vec<_> = positions.collect();
    if found.is_empty() {
        return false;
    }
    let remaining = text.len() - found.len() * key_len;
    let size = remaining.saturating_add(found.len().saturating_mul(with_len));
    let mut dst = output(context, size);
    if dst.is_null() {
        return true;
    }
    let mut start = 0;
    for pos in found {
        let count = pos - start;
        std::ptr::copy_nonoverlapping(text.as_ptr().add(start), dst, count);
        dst = dst.add(count);
        write_replacement(dst);
        dst = dst.add(with_len);
        start = pos + key_len;
    }
    std::ptr::copy_nonoverlapping(text.as_ptr().add(start), dst, text.len() - start);
    true
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_replace(
    text: *const u32,
    len: usize,
    key: *const u32,
    n: usize,
    with: *const u32,
    m: usize,
    from: i32,
    nocase: bool,
    first: bool,
    out: Output,
    ctx: *mut c_void,
) -> bool {
    let (text, key, with) = (input(text, len), input(key, n), input(with, m));
    let hits = occurrences(text, key, from, nocase, first, |c| c);
    replace(text, n, hits, m, out, ctx, |dst| {
        std::ptr::copy_nonoverlapping(with.as_ptr(), dst, m)
    })
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_replace_bytes(
    text: *const u32,
    len: usize,
    key: *const c_char,
    n: usize,
    with: *const c_char,
    m: usize,
    from: i32,
    nocase: bool,
    first: bool,
    out: Output,
    ctx: *mut c_void,
) -> bool {
    let (text, key, with) = (input(text, len), input(key, n), input(with, m));
    let hits = occurrences(text, key, from, nocase, first, |c| widen_key(c, n, nocase));
    replace(text, n, hits, m, out, ctx, |dst| {
        for (i, &unit) in with.iter().enumerate() {
            dst.add(i).write(if first {
                unit as u32
            } else {
                u32::from(unit as u8)
            });
        }
    })
}

unsafe fn replace_chars<T: Copy>(
    text: &[u32],
    keys: &[T],
    with: u32,
    out: Output,
    ctx: *mut c_void,
    convert: impl Fn(T) -> u32,
) -> bool {
    if keys.is_empty() || (keys.len() == 1 && convert(keys[0]) == 0) {
        return false;
    }
    let matches = |c: u32| keys.iter().any(|&k| convert(k) == c);
    let Some(first) = text.iter().position(|&c| matches(c)) else {
        return false;
    };
    let size = if with == 0 {
        first + text[first..].iter().filter(|&&c| !matches(c)).count()
    } else {
        text.len()
    };
    let mut dst = out(ctx, size);
    if dst.is_null() {
        return true;
    }
    std::ptr::copy_nonoverlapping(text.as_ptr(), dst, first);
    dst = dst.add(first);
    for &c in &text[first..] {
        let unit = if matches(c) {
            if with == 0 {
                continue;
            }
            with
        } else {
            c
        };
        dst.write(unit);
        dst = dst.add(1);
    }
    true
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_replace_chars(
    text: *const u32,
    len: usize,
    key: *const u32,
    n: usize,
    with: u32,
    out: Output,
    ctx: *mut c_void,
) -> bool {
    replace_chars(input(text, len), input(key, n), with, out, ctx, |c| c)
}
#[no_mangle]
pub unsafe extern "C" fn rd_string_replace_chars_bytes(
    text: *const u32,
    len: usize,
    key: *const c_char,
    n: usize,
    with: u32,
    out: Output,
    ctx: *mut c_void,
) -> bool {
    replace_chars(input(text, len), input(key, n), with, out, ctx, |c| {
        c as u32
    })
}

const NEWLINE: u32 = b'\n' as u32;

#[no_mangle]
pub unsafe extern "C" fn rd_string_indent(
    text: *const u32,
    len: usize,
    prefix: *const u32,
    n: usize,
    out: Output,
    ctx: *mut c_void,
) {
    let prefix = input(prefix, n);
    let mut result = Vec::with_capacity(len);
    for line in input(text, len).split_inclusive(|&c| c == NEWLINE) {
        if line != [NEWLINE] {
            result.extend_from_slice(prefix);
        }
        result.extend_from_slice(line);
    }
    write_output(out, ctx, &result);
}
#[no_mangle]
pub unsafe extern "C" fn rd_string_dedent(
    text: *const u32,
    len: usize,
    out: Output,
    ctx: *mut c_void,
) {
    let mut result = Vec::with_capacity(len);
    let mut indent = None;
    for line in input(text, len).split_inclusive(|&c| c == NEWLINE) {
        if let Some(first) = line.iter().position(|&c| c > 32) {
            let prefix = indent.get_or_insert(&line[..first]);
            let skip = line
                .iter()
                .zip(prefix.iter())
                .take_while(|(a, b)| a == b)
                .count();
            result.extend_from_slice(&line[skip..]);
        } else if line.last() == Some(&NEWLINE) {
            result.push(NEWLINE);
        }
    }
    write_output(out, ctx, &result);
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_repeat(
    text: *const u32,
    len: usize,
    count: i32,
    out: Output,
    ctx: *mut c_void,
) {
    if count <= 0 || len == 0 {
        return;
    }
    let size = len.saturating_mul(count as usize);
    let dst = out(ctx, size);
    if dst.is_null() {
        return;
    }
    std::ptr::copy_nonoverlapping(text, dst, len);
    let mut copied = len;
    while copied < size {
        let block = copied.min(size - copied);
        std::ptr::copy_nonoverlapping(dst, dst.add(copied), block);
        copied += block;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_reverse(text: *const u32, len: usize, dst: *mut u32) {
    for (i, &c) in input(text, len).iter().rev().enumerate() {
        dst.add(i).write(c);
    }
    dst.add(len).write(0);
}

fn trim(text: &[u32], left: bool, right: bool, remove: impl Fn(u32) -> bool) -> super::StringRange {
    let start = if left {
        text.iter().take_while(|&&c| remove(c)).count()
    } else {
        0
    };
    let rest = &text[start..];
    let trailing = if right {
        rest.iter().rev().take_while(|&&c| remove(c)).count()
    } else {
        0
    };
    super::StringRange {
        start: start as i32,
        len: (rest.len() - trailing) as i32,
    }
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_strip_edges(
    src: *const u32,
    len: usize,
    left: bool,
    right: bool,
    part: &mut super::StringRange,
) {
    *part = trim(input(src, len), left, right, |c| c <= 32);
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_strip_chars(
    src: *const u32,
    len: usize,
    keys: *const u32,
    n: usize,
    left: bool,
    part: &mut super::StringRange,
) {
    let keys = input(keys, n);
    *part = trim(input(src, len), left, !left, |c| keys.contains(&c));
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_strip_escapes(
    src: *const u32,
    len: usize,
    out: Output,
    context: *mut c_void,
) {
    let text = input(src, len);
    let mut dst = out(context, text.iter().filter(|&&c| c >= 32).count());
    if dst.is_null() {
        return;
    }
    for &c in text.iter().filter(|&&c| c >= 32) {
        dst.write(c);
        dst = dst.add(1);
    }
}

#[repr(C)]
pub struct StringPiece {
    data: *const c_void,
    len: usize,
    bytes: bool,
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_join(
    parts: *const StringPiece,
    count: usize,
    sep: *const u32,
    n: usize,
    output: Output,
    context: *mut c_void,
) {
    let parts = input(parts, count);
    let sep = input(sep, n);
    let size = parts
        .iter()
        .fold(n.saturating_mul(count.saturating_sub(1)), |len, p| {
            len.saturating_add(p.len)
        });
    let mut dst = output(context, size);
    if dst.is_null() {
        return;
    }
    for (i, part) in parts.iter().enumerate() {
        if i > 0 && n > 0 {
            std::ptr::copy_nonoverlapping(sep.as_ptr(), dst, n);
            dst = dst.add(n);
        }
        if part.bytes {
            for &b in input(part.data.cast::<c_char>(), part.len) {
                dst.write(b as u32);
                dst = dst.add(1);
            }
        } else if part.len > 0 {
            std::ptr::copy_nonoverlapping(part.data.cast::<u32>(), dst, part.len);
            dst = dst.add(part.len);
        }
    }
}
