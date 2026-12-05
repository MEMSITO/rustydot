//**************************************************************************
//  search.rs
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

use super::{case_mapping, input};
use std::{cmp::Ordering, ffi::c_char};

fn map_case(c: u32, table: &[(u32, u32)]) -> u32 {
    table
        .binary_search_by_key(&c, |&(from, _)| from)
        .map_or(c, |i| table[i].1)
}

#[no_mangle]
pub extern "C" fn rd_string_lower(c: u32) -> u32 {
    if c < 128 {
        (c as u8).to_ascii_lowercase() as u32
    } else {
        map_case(c, case_mapping::LOWER)
    }
}

#[no_mangle]
pub extern "C" fn rd_string_upper(c: u32) -> u32 {
    if c < 128 {
        (c as u8).to_ascii_uppercase() as u32
    } else {
        map_case(c, case_mapping::UPPER)
    }
}

fn lower(c: u32, nocase: bool) -> u32 {
    if nocase {
        rd_string_lower(c)
    } else {
        c
    }
}

fn upper(c: u32, nocase: bool) -> u32 {
    if nocase {
        rd_string_upper(c)
    } else {
        c
    }
}

pub(super) fn find<T: Copy>(
    text: &[u32],
    key: &[T],
    from: i32,
    reverse: bool,
    convert: impl Fn(T) -> u32,
    nocase: bool,
) -> Option<usize> {
    let last = text.len().checked_sub(key.len())?;
    let start = if from < 0 {
        (last + 1).checked_sub(from.unsigned_abs() as usize)?
    } else {
        from as usize
    };
    if key.is_empty() || start > last {
        return None;
    }
    let first = lower(convert(key[0]), nocase);
    let matches = |i: usize| {
        lower(text[i], nocase) == first
            && text[i + 1..i + key.len()]
                .iter()
                .zip(&key[1..])
                .all(|(&a, &b)| lower(a, nocase) == lower(convert(b), nocase))
    };
    if reverse {
        (0..=start).rfind(|&i| matches(i))
    } else {
        (start..=last).find(|&i| matches(i))
    }
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_find(
    text: *const u32,
    len: usize,
    key: *const u32,
    n: usize,
    from: i32,
    reverse: bool,
    nocase: bool,
) -> i32 {
    find(
        input(text, len),
        input(key, n),
        from,
        reverse,
        |c| c,
        nocase,
    )
    .map_or(-1, |i| i as i32)
}

// The legacy overload widens a single char and case-insensitive keys as plain char.
pub(super) fn widen_key(c: c_char, len: usize, nocase: bool) -> u32 {
    if len == 1 || nocase {
        c as u32
    } else {
        c as u8 as u32
    }
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_find_bytes(
    text: *const u32,
    len: usize,
    key: *const c_char,
    n: usize,
    from: i32,
    reverse: bool,
    nocase: bool,
) -> i32 {
    find(
        input(text, len),
        input(key, n),
        from,
        reverse,
        |c| widen_key(c, n, nocase),
        nocase,
    )
    .map_or(-1, |i| i as i32)
}

fn count<T: Copy>(
    text: &[u32],
    key: &[T],
    from: i32,
    to: i32,
    convert: impl Fn(T) -> u32,
    nocase: bool,
) -> i32 {
    let end = if to == 0 {
        text.len()
    } else {
        text.len().min(to as usize)
    };
    if from < 0 || to < 0 || from as usize >= end || key.is_empty() {
        return 0;
    }
    let mut rest = &text[from as usize..end];
    let mut total = 0;
    while let Some(index) = find(rest, key, 0, false, &convert, nocase) {
        total += 1;
        rest = &rest[index + key.len()..];
    }
    total
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_count(
    text: *const u32,
    len: usize,
    key: *const u32,
    n: usize,
    from: i32,
    to: i32,
    nocase: bool,
) -> i32 {
    count(input(text, len), input(key, n), from, to, |c| c, nocase)
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_count_bytes(
    text: *const u32,
    len: usize,
    key: *const c_char,
    n: usize,
    from: i32,
    to: i32,
    nocase: bool,
) -> i32 {
    count(
        input(text, len),
        input(key, n),
        from,
        to,
        |c| widen_key(c, n, nocase),
        nocase,
    )
}

fn to_nul(text: &[u32]) -> &[u32] {
    text.split(|&c| c == 0).next().unwrap_or_default()
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_subsequence(
    key: *const u32,
    n: usize,
    text: *const u32,
    len: usize,
    nocase: bool,
) -> bool {
    if n == 0 {
        return true;
    }
    if n > len {
        return false;
    }
    let key = to_nul(input(key, n));
    let mut text = to_nul(input(text, len)).iter();
    !key.is_empty()
        && key
            .iter()
            .all(|&k| text.any(|&c| lower(k, nocase) == lower(c, nocase)))
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_match(
    text: *const u32,
    len: usize,
    pattern: *const u32,
    n: usize,
    nocase: bool,
) -> bool {
    if len == 0 || n == 0 {
        return false;
    }
    let text = to_nul(input(text, len));
    let pattern = to_nul(input(pattern, n));
    let (mut i, mut j) = (0, 0);
    // Only the most recent star needs to be extended on a mismatch.
    let mut star = None;
    while i < text.len() {
        match pattern.get(j).copied() {
            Some(42) => {
                j += 1;
                star = Some((i, j));
            }
            Some(c)
                if if c == 63 {
                    text[i] != 46
                } else {
                    upper(c, nocase) == upper(text[i], nocase)
                } =>
            {
                i += 1;
                j += 1;
            }
            _ => match star {
                Some((start, next)) => {
                    i = start + 1;
                    j = next;
                    star = Some((i, next));
                }
                None => return false,
            },
        }
    }
    pattern[j..].iter().all(|&c| c == 42)
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_similarity(
    text: *const u32,
    len: usize,
    other: *const u32,
    n: usize,
) -> f32 {
    let (a, b) = (input(text, len), input(other, n));
    if a == b {
        return 1.0;
    }
    if len < 2 || n < 2 {
        return 0.0;
    }
    let common = a
        .windows(2)
        .filter(|pair| b.windows(2).any(|q| q == *pair))
        .count();
    2.0 * common as f32 / (len + n - 2) as f32
}

fn digit(c: u32) -> bool {
    (48..=57).contains(&c)
}

fn take_number<'a>(text: &mut &'a [u32]) -> &'a [u32] {
    let end = text.iter().position(|&c| !digit(c)).unwrap_or(text.len());
    let (number, rest) = text.split_at(end);
    *text = rest;
    &number[number.iter().position(|&c| c != 48).unwrap_or(number.len())..]
}

fn compare(mut a: &[u32], mut b: &[u32], nocase: bool, natural: bool, file: bool) -> Ordering {
    if file {
        while let (Some(&x), Some(&y)) = (a.first(), b.first()) {
            match (x == 95, y == 95) {
                (true, true) => {
                    a = &a[1..];
                    b = &b[1..];
                }
                (true, false) => return (y == 46).cmp(&false).then(Ordering::Less),
                (false, true) => return (x != 46).cmp(&false).then(Ordering::Less),
                _ => break,
            }
        }
    }
    if natural {
        while a.first() == Some(&46) || b.first() == Some(&46) {
            match (a.first() == Some(&46), b.first() == Some(&46)) {
                (true, true) => {
                    a = &a[1..];
                    b = &b[1..];
                }
                (true, false) => return Ordering::Less,
                _ => return Ordering::Greater,
            }
            // Preserve the engine's ordering of a leading-dot-only name.
            if b.is_empty() {
                return Ordering::Greater;
            }
            if a.is_empty() {
                return Ordering::Less;
            }
        }
    }
    while let (Some(&x), Some(&y)) = (a.first(), b.first()) {
        let order = if natural && digit(x) && digit(y) {
            let (left, right) = (take_number(&mut a), take_number(&mut b));
            left.len().cmp(&right.len()).then_with(|| left.cmp(right))
        } else {
            a = &a[1..];
            b = &b[1..];
            if natural && digit(x) != digit(y) {
                digit(y).cmp(&digit(x))
            } else {
                upper(x, nocase).cmp(&upper(y, nocase))
            }
        };
        if order != Ordering::Equal {
            return order;
        }
    }
    a.len().cmp(&b.len())
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_compare(
    text: *const u32,
    len: usize,
    other: *const u32,
    n: usize,
    nocase: bool,
    natural: bool,
    file: bool,
) -> i8 {
    if !natural && (len == 0 || n == 0) {
        return len.cmp(&n) as i8;
    }
    compare(
        to_nul(input(text, len)),
        to_nul(input(other, n)),
        nocase,
        natural,
        file,
    ) as i8
}
