//**************************************************************************
//  encoding.rs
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
    search::{rd_string_lower, rd_string_upper},
};
use std::ffi::c_void;

type Report = Option<extern "C" fn(*const c_void, usize, u32)>;
const REPLACEMENT: u32 = 0xfffd;

// Decoders receive room for len code points and a terminator. Encoders
// receive the exact length from the sizing pass and one extra terminator.
#[no_mangle]
pub unsafe extern "C" fn rd_string_decode_utf8(
    src: *const u8,
    len: usize,
    dst: *mut u32,
    valid: *mut bool,
    report: Report,
    context: *const c_void,
) -> usize {
    let bytes = input(src, len);
    let mut i = if bytes.starts_with(&[0xef, 0xbb, 0xbf]) {
        3
    } else {
        0
    };
    let mut written = 0;
    *valid = true;
    while i < len && bytes[i] != 0 {
        let lead = bytes[i];
        let width = match lead {
            0..=0x7f => 1,
            0xc2..=0xdf => 2,
            0xe0..=0xef => 3,
            0xf0..=0xf4 => 4,
            _ => 0,
        };
        let mut consumed = 1;
        let mut code = if width <= 1 {
            lead as u32
        } else {
            (lead & (0x7f >> width)) as u32
        };
        while consumed < width {
            let Some(&next) = bytes.get(i + consumed) else {
                consumed = 1;
                break;
            };
            if next == 0 {
                consumed = 1;
                break;
            }
            let allowed = match (consumed, lead) {
                (1, 0xe0) => 0xa0..=0xbf,
                (1, 0xed) => 0x80..=0x9f,
                (1, 0xf0) => 0x90..=0xbf,
                (1, 0xf4) => 0x80..=0x8f,
                _ => 0x80..=0xbf,
            };
            if !allowed.contains(&next) {
                break;
            }
            code = (code << 6) | u32::from(next & 63);
            consumed += 1;
        }
        if consumed != width {
            *valid = false;
            if let Some(f) = report {
                f(context, i, lead.into());
            }
            code = REPLACEMENT;
        }
        dst.add(written).write(code);
        written += 1;
        i += consumed;
    }
    dst.add(written).write(0);
    written
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_decode_utf16(
    src: *const u16,
    len: usize,
    little: bool,
    dst: *mut u32,
    valid: *mut bool,
    report: Report,
    context: *const c_void,
) -> usize {
    let units = input(src, len);
    let (swap, mut i) = match units.first() {
        Some(0xfeff) => (false, 1),
        Some(0xfffe) => (true, 1),
        _ => (!little, 0),
    };
    let read = |v: u16| u32::from(if swap { v.swap_bytes() } else { v });
    let mut written = 0;
    *valid = true;
    while i < len && units[i] != 0 {
        let at = i;
        let mut code = read(units[i]);
        i += 1;
        if (0xd800..=0xdbff).contains(&code) {
            if let Some(trail) = units
                .get(i)
                .copied()
                .map(read)
                .filter(|c| (0xdc00..=0xdfff).contains(c))
            {
                code = 0x10000 + ((code - 0xd800) << 10) + trail - 0xdc00;
                i += 1;
            }
        }
        if (0xd800..=0xdfff).contains(&code) {
            *valid = false;
            if let Some(f) = report {
                f(context, at, code);
            }
        }
        dst.add(written).write(code);
        written += 1;
    }
    dst.add(written).write(0);
    written
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_encode_utf8(
    src: *const u32,
    len: usize,
    dst: *mut u8,
    widths: *mut u8,
    report: Report,
    context: *const c_void,
) -> usize {
    let mut written = 0usize;
    for (i, &unit) in input(src, len).iter().enumerate() {
        // Preserve the engine's legacy 5- and 6-byte encodings.
        let (mut code, width) = match unit {
            0..=0x7f => (unit, 1),
            0x80..=0x7ff => (unit, 2),
            0x800..=0xffff => (unit, 3),
            0x10000..=0x1fffff => (unit, 4),
            0x200000..=0x3ffffff => (unit, 5),
            0x4000000..=0x7fffffff => (unit, 6),
            _ => (REPLACEMENT, 3),
        };
        if unit > 0x1fffff {
            if let Some(f) = report {
                f(context, i, unit);
            }
        }
        if !widths.is_null() {
            widths.add(i).write(width as u8);
        }
        if !dst.is_null() {
            for j in (1..width).rev() {
                dst.add(written + j).write(0x80 | (code as u8 & 63));
                code >>= 6;
            }
            let prefix = [0, 0, 0xc0, 0xe0, 0xf0, 0xf8, 0xfc][width];
            dst.add(written).write(prefix | code as u8);
        }
        written = written.saturating_add(width);
    }
    if !dst.is_null() {
        dst.add(written).write(0);
    }
    written
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_encode_utf16(
    src: *const u32,
    len: usize,
    dst: *mut u16,
    report: Report,
    context: *const c_void,
) -> usize {
    let mut written = 0usize;
    for (i, &unit) in input(src, len).iter().enumerate() {
        if char::from_u32(unit).is_none() {
            if let Some(f) = report {
                f(context, i, unit);
            }
        }
        let code = if unit > 0x10ffff { REPLACEMENT } else { unit };
        if code <= 0xffff {
            if !dst.is_null() {
                dst.add(written).write(code as u16);
            }
            written += 1;
        } else {
            let scalar = code - 0x10000;
            if !dst.is_null() {
                dst.add(written).write(0xd800 + (scalar >> 10) as u16);
                dst.add(written + 1).write(0xdc00 + (scalar & 1023) as u16);
            }
            written += 2;
        }
    }
    if !dst.is_null() {
        dst.add(written).write(0);
    }
    written
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_change_case(
    src: *const u32,
    len: usize,
    dst: *mut u32,
    upper: bool,
) {
    for (i, &c) in input(src, len).iter().enumerate() {
        dst.add(i).write(if upper {
            rd_string_upper(c)
        } else {
            rd_string_lower(c)
        });
    }
    dst.add(len).write(0);
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_hex_encode(src: *const u8, len: usize, dst: *mut u32) {
    let digits = b"0123456789abcdef";
    for (i, &byte) in input(src, len).iter().enumerate() {
        dst.add(i * 2).write(digits[(byte >> 4) as usize].into());
        dst.add(i * 2 + 1)
            .write(digits[(byte & 15) as usize].into());
    }
    dst.add(len * 2).write(0);
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_hex_decode(src: *const u32, len: usize, dst: *mut u8) -> i32 {
    for (i, pair) in input(src, len).chunks_exact(2).enumerate() {
        let digit = |c| char::from_u32(c).and_then(|c| c.to_digit(16));
        let Some(hi) = digit(pair[0]) else {
            return (2 * i) as i32;
        };
        let Some(lo) = digit(pair[1]) else {
            return (2 * i + 1) as i32;
        };
        dst.add(i).write((hi * 16 + lo) as u8);
    }
    -1
}

fn xml_entity(after_amp: &[u32]) -> Option<(u32, usize)> {
    if after_amp.first() == Some(&u32::from(b'#')) {
        let hex = after_amp.get(1) == Some(&u32::from(b'x'));
        let start = if hex { 2 } else { 1 };
        let radix = if hex { 16 } else { 10 };
        let mut value = 0u32;
        for (i, &c) in after_amp.iter().enumerate().skip(start) {
            if c == u32::from(b';') {
                return (value != 0).then_some((value, i + 1));
            }
            let digit = char::from_u32(c)?.to_digit(radix)?;
            value = value.checked_mul(radix)?.checked_add(digit)?;
        }
    } else {
        for (name, value) in [
            ("gt;", '>'),
            ("lt;", '<'),
            ("amp;", '&'),
            ("quot;", '"'),
            ("apos;", '\''),
        ] {
            if after_amp
                .get(..name.len())
                .is_some_and(|s| s.iter().copied().eq(name.bytes().map(u32::from)))
            {
                return Some((value.into(), name.len()));
            }
        }
    }
    None
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_xml_unescape(
    src: *const u32,
    len: usize,
    output: super::Output,
    context: *mut c_void,
) {
    let text = input(src, len);
    let mut decoded = Vec::with_capacity(len);
    let mut pos = 0;
    while pos < len {
        let c = text[pos];
        pos += 1;
        if c == u32::from(b'&') {
            if let Some((value, used)) = xml_entity(&text[pos..]) {
                decoded.push(value);
                pos += used;
                continue;
            }
        }
        decoded.push(c);
    }
    super::write_output(output, context, &decoded);
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_uri_encode(
    src: *const u8,
    len: usize,
    out: super::Output,
    context: *mut c_void,
) {
    let bytes = input(src, len);
    let plain = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'~' | b'_');
    let encoded_len = len.saturating_add(
        bytes
            .iter()
            .filter(|&&b| !plain(b))
            .count()
            .saturating_mul(2),
    );
    let mut dst = out(context, encoded_len);
    if dst.is_null() {
        return;
    }
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    for &b in bytes {
        if plain(b) {
            dst.write(b.into());
            dst = dst.add(1);
        } else {
            dst.write(b'%'.into());
            dst.add(1).write(HEX[(b >> 4) as usize].into());
            dst.add(2).write(HEX[(b & 15) as usize].into());
            dst = dst.add(3);
        }
    }
}

// Decode in place. A malformed escape beginning with a hex digit drops the
// percent sign, as in String::uri_decode. The caller owns the terminator.
#[no_mangle]
pub unsafe extern "C" fn rd_string_uri_decode(
    buf: *mut u8,
    len: usize,
    plus_as_space: bool,
) -> usize {
    if len == 0 {
        return 0;
    }
    let bytes = std::slice::from_raw_parts_mut(buf, len);
    let mut read = 0;
    let mut written = 0;
    while read < len {
        let mut b = bytes[read];
        read += 1;
        if b == b'%' && len - read >= 2 {
            if let Some(high) = char::from(bytes[read]).to_digit(16) {
                let Some(low) = char::from(bytes[read + 1]).to_digit(16) else {
                    continue;
                };
                b = (high * 16 + low) as u8;
                read += 2;
            }
        } else if plus_as_space && b == b'+' {
            b = b' ';
        }
        bytes[written] = b;
        written += 1;
    }
    written
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_decode_bytes(
    src: *const u8,
    len: usize,
    latin1: bool,
    dst: *mut u32,
    report: Report,
    context: *const c_void,
) -> bool {
    let mut valid = true;
    for (i, &b) in input(src, len).iter().enumerate() {
        let c = if b == 0 || (!latin1 && !b.is_ascii()) {
            if let Some(f) = report {
                f(context, i, b.into());
            }
            // An embedded NUL is replaced in both modes, without failing append_ascii.
            valid &= b == 0;
            REPLACEMENT
        } else {
            b.into()
        };
        dst.add(i).write(c);
    }
    dst.add(len).write(0);
    valid
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_decode_utf32(
    src: *const u32,
    len: usize,
    dst: *mut u32,
    report: Report,
    context: *const c_void,
) -> bool {
    let mut valid = true;
    for (i, &c) in input(src, len).iter().enumerate() {
        if c == 0 || char::from_u32(c).is_none() {
            valid = false;
            if let Some(f) = report {
                f(context, i, c);
            }
            dst.add(i).write(REPLACEMENT);
        } else {
            dst.add(i).write(c);
        }
    }
    dst.add(len).write(0);
    valid
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_encode_bytes(
    src: *const u32,
    len: usize,
    latin1: bool,
    dst: *mut u8,
    report: Report,
    context: *const c_void,
) {
    let max = if latin1 { 255 } else { 127 };
    for (i, &c) in input(src, len).iter().enumerate() {
        let b = if c <= max {
            c as u8
        } else {
            if let Some(f) = report {
                f(context, i, c);
            }
            b' '
        };
        dst.add(i).write(b);
    }
    dst.add(len).write(0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf8_width_map_matches_bytes_written_for_invalid_codepoints() {
        let text = [0x41, 0x80, 0x1f642, u32::MAX];
        let mut widths = [0; 4];
        let mut dst = [0xff; 11];
        unsafe {
            let len = rd_string_encode_utf8(
                text.as_ptr(),
                text.len(),
                std::ptr::null_mut(),
                widths.as_mut_ptr(),
                None,
                std::ptr::null(),
            );
            assert_eq!(widths, [1, 2, 4, 3]);
            assert_eq!(len, 10);
            assert_eq!(
                rd_string_encode_utf8(
                    text.as_ptr(),
                    text.len(),
                    dst.as_mut_ptr(),
                    std::ptr::null_mut(),
                    None,
                    std::ptr::null()
                ),
                len
            );
        }
        assert_eq!(&dst[7..], &[0xef, 0xbf, 0xbd, 0]);
    }
}
