//**************************************************************************
//  numeric.rs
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

use super::{input, write_output, Output};
use std::ffi::c_void;

const PLUS: u32 = b'+' as u32;
const MINUS: u32 = b'-' as u32;
const DOT: u32 = b'.' as u32;
const ZERO: u32 = b'0' as u32;
const E: u32 = b'E' as u32;
const SMALL_E: u32 = b'e' as u32;

pub(super) fn digit(c: u32) -> bool {
    (ZERO..=b'9' as u32).contains(&c)
}
fn unsigned(text: &[u32]) -> &[u32] {
    if matches!(text.first(), Some(&PLUS | &MINUS)) {
        &text[1..]
    } else {
        text
    }
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_numeric(src: *const u32, len: usize) -> bool {
    let text = input(src, len);
    let digits = text.strip_prefix(&[MINUS]).unwrap_or(text);
    !text.is_empty()
        && digits.iter().all(|&c| digit(c) || c == DOT)
        && digits.iter().filter(|&&c| c == DOT).count() <= 1
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_valid_integer(
    src: *const u32,
    len: usize,
    hex: bool,
    prefix: bool,
) -> bool {
    let mut text = unsigned(input(src, len));
    if prefix {
        let Some(rest) = text.strip_prefix(&[ZERO, b'x' as u32]) else {
            return false;
        };
        text = rest;
    }
    !text.is_empty()
        && text.iter().all(|&c| {
            if hex {
                c < 128 && (c as u8).is_ascii_hexdigit()
            } else {
                digit(c)
            }
        })
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_valid_float(src: *const u32, len: usize) -> bool {
    let text = unsigned(input(src, len));
    let exponent = text.iter().position(|&c| matches!(c, E | SMALL_E));
    let mantissa = &text[..exponent.unwrap_or(text.len())];
    let mut dot = false;
    let mut digits = false;
    for &c in mantissa {
        if digit(c) {
            digits = true;
        } else if c == DOT && !dot {
            dot = true;
        } else {
            return false;
        }
    }
    digits && exponent.is_none_or(|i| unsigned(&text[i + 1..]).iter().all(|&c| digit(c)))
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_format_integer(
    mut magnitude: u64,
    negative: bool,
    base: u32,
    upper: bool,
    output: Output,
    context: *mut c_void,
) {
    if !(2..=36).contains(&base) {
        return;
    }
    let alphabet = if upper {
        b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ"
    } else {
        b"0123456789abcdefghijklmnopqrstuvwxyz"
    };
    let mut digits = [0u32; 65];
    let mut start = digits.len();
    loop {
        start -= 1;
        digits[start] = alphabet[(magnitude % u64::from(base)) as usize].into();
        magnitude /= u64::from(base);
        if magnitude == 0 {
            break;
        }
    }
    if negative {
        start -= 1;
        digits[start] = MINUS;
    }
    write_output(output, context, &digits[start..]);
}

fn accumulate(value: i64, digit: u32, base: u32, negative: bool) -> Option<i64> {
    let digit = i64::from(digit);
    value
        .checked_mul(base.into())?
        .checked_add(if negative { -digit } else { digit })
}

fn limit(negative: bool) -> i64 {
    if negative {
        i64::MIN
    } else {
        i64::MAX
    }
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_parse_radix(
    src: *const u32,
    len: usize,
    base: u32,
    invalid: *mut i32,
    overflow: *mut bool,
) -> i64 {
    *invalid = -1;
    *overflow = false;
    if !matches!(base, 2 | 16) {
        return 0;
    }
    let text = input(src, len);
    let negative = text.first() == Some(&MINUS);
    let mut start = usize::from(negative);
    let prefix = if base == 2 { b'b' } else { b'x' };
    if len > 2
        && text.get(start) == Some(&ZERO)
        && text
            .get(start + 1)
            .is_some_and(|&c| c == u32::from(prefix) || c == u32::from(prefix.to_ascii_uppercase()))
    {
        start += 2;
    }
    let mut value = 0;
    for (i, &c) in text[start..].iter().enumerate() {
        if c == 0 {
            break;
        }
        let Some(d) = char::from_u32(c).and_then(|c| c.to_digit(base)) else {
            *invalid = (start + i) as i32;
            return 0;
        };
        let Some(next) = accumulate(value, d, base, negative) else {
            *overflow = true;
            return limit(negative);
        };
        value = next;
    }
    value
}

pub(crate) fn integer<T: Copy + Into<u32>>(
    text: &[T],
    stop_at_dot: bool,
    overflow: &mut bool,
) -> i64 {
    *overflow = false;
    let mut value = 0;
    let mut negative = false;
    for &unit in text {
        let c = unit.into();
        if stop_at_dot && c == DOT {
            break;
        }
        if digit(c) {
            let Some(next) = accumulate(value, c - ZERO, 10, negative) else {
                *overflow = true;
                return limit(negative);
            };
            value = next;
        } else if value == 0 && c == MINUS {
            negative = !negative;
        }
    }
    value
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_integer8(
    src: *const u8,
    len: usize,
    dot: bool,
    overflow: &mut bool,
) -> i64 {
    integer(input(src, len), dot, overflow)
}
#[no_mangle]
pub unsafe extern "C" fn rd_string_integer16(
    src: *const u16,
    len: usize,
    dot: bool,
    overflow: &mut bool,
) -> i64 {
    integer(input(src, len), dot, overflow)
}
#[no_mangle]
pub unsafe extern "C" fn rd_string_integer32(
    src: *const u32,
    len: usize,
    dot: bool,
    overflow: &mut bool,
) -> i64 {
    integer(input(src, len), dot, overflow)
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_scan_integer(
    src: *const u32,
    len: usize,
    overflow: &mut bool,
) -> i64 {
    *overflow = false;
    let text = input(src, len);
    let Some(start) = text
        .iter()
        .position(|&c| c == 0 || digit(c) || matches!(c, MINUS | PLUS))
    else {
        return 0;
    };
    let negative = text[start] == MINUS;
    let mut value = 0;
    for &c in &text[start + usize::from(matches!(text[start], MINUS | PLUS))..] {
        if !digit(c) {
            break;
        }
        let Some(next) = accumulate(value, c - ZERO, 10, negative) else {
            *overflow = true;
            return limit(negative);
        };
        value = next;
    }
    value
}

// Match the engine's decimal conversion and end-pointer rules. Reading one
// unit at a time lets tokenizers parse a short prefix of a large buffer.
pub(crate) unsafe fn parse_float<T: Copy + Into<u32>>(
    src: *const T,
    consumed: &mut usize,
    clamped: &mut bool,
) -> f64 {
    let at = |i: usize| (*src.add(i)).into();
    let mut i = 0;
    while matches!(at(i), 32 | 9 | 10) {
        i += 1;
    }
    let negative = at(i) == MINUS;
    if matches!(at(i), MINUS | PLUS) {
        i += 1;
    }
    let start = i;
    let mut digits = 0usize;
    let mut decimal = None;
    while digit(at(i)) || (at(i) == DOT && decimal.is_none()) {
        if at(i) == DOT {
            decimal = Some(digits);
        } else {
            digits += 1;
        }
        i += 1;
    }
    *clamped = false;
    if digits == 0 {
        *consumed = 0;
        return if negative { -0.0 } else { 0.0 };
    }
    let kept = digits.min(18);
    let mut exponent = decimal.unwrap_or(digits) as i64 - kept as i64;
    let mut high = 0u32;
    let mut low = 0u32;
    let mut pos = start;
    for d in 0..kept {
        if at(pos) == DOT {
            pos += 1;
        }
        let block = if kept - d > 9 { &mut high } else { &mut low };
        *block = *block * 10 + (at(pos) - ZERO);
        pos += 1;
    }
    let mut fraction = 1.0e9 * f64::from(high) + f64::from(low);
    if matches!(at(i), E | SMALL_E) {
        let mark = i;
        i += 1;
        let minus = at(i) == MINUS;
        if matches!(at(i), PLUS | MINUS) {
            i += 1;
        }
        if !digit(at(i)) {
            // A missing exponent leaves the endpoint on E and the unscaled mantissa.
            *consumed = mark;
            return if negative { -fraction } else { fraction };
        }
        let mut explicit = 0i64;
        while digit(at(i)) {
            explicit = explicit
                .saturating_mul(10)
                .saturating_add(i64::from(at(i) - ZERO));
            i += 1;
        }
        exponent = if minus {
            exponent.saturating_sub(explicit)
        } else {
            exponent.saturating_add(explicit)
        };
    }
    *consumed = i;
    *clamped = exponent.unsigned_abs() > 511;
    let exp = exponent.unsigned_abs().min(511);
    let powers = [1e1, 1e2, 1e4, 1e8, 1e16, 1e32, 1e64, 1e128, 1e256];
    let mut scale = 1.0;
    for (bit, power) in powers.iter().enumerate() {
        if exp & (1 << bit) != 0 {
            scale *= power;
        }
    }
    if exponent < 0 {
        fraction /= scale;
    } else {
        fraction *= scale;
    }
    if negative {
        -fraction
    } else {
        fraction
    }
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_float8(
    src: *const u8,
    end: &mut usize,
    clamped: &mut bool,
) -> f64 {
    parse_float(src, end, clamped)
}
#[no_mangle]
pub unsafe extern "C" fn rd_string_float16(
    src: *const u16,
    end: &mut usize,
    clamped: &mut bool,
) -> f64 {
    parse_float(src, end, clamped)
}
#[no_mangle]
pub unsafe extern "C" fn rd_string_float32(
    src: *const u32,
    end: &mut usize,
    clamped: &mut bool,
) -> f64 {
    parse_float(src, end, clamped)
}
