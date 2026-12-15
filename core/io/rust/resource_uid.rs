//**************************************************************************
//  resource_uid.rs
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

use super::input;

// GH-83843: the original alphabet skipped z and 9. Existing assets depend on base 34.
const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxy012345678";
const BASE: u64 = ALPHABET.len() as u64;
const PREFIX: &[u8] = b"uid://";

fn encode(id: i64, out: &mut [u32; 19]) -> usize {
    for (dst, &c) in out.iter_mut().zip(PREFIX) {
        *dst = c.into();
    }
    let digits = &mut out[PREFIX.len()..];
    if id < 0 {
        for (dst, &c) in digits.iter_mut().zip(b"<invalid>") {
            *dst = c.into();
        }
        return 15;
    }
    let mut value = id as u64;
    let mut n = 0;
    loop {
        digits[n] = ALPHABET[(value % BASE) as usize].into();
        n += 1;
        value /= BASE;
        if value == 0 {
            break;
        }
    }
    digits[..n].reverse();
    PREFIX.len() + n
}

fn decode(text: &[u32]) -> i64 {
    if !text
        .iter()
        .take(PREFIX.len())
        .copied()
        .eq(PREFIX.iter().copied().map(u32::from))
    {
        return -1;
    }
    let mut id = 0u64;
    for &c in &text[PREFIX.len()..] {
        // The reader has always accepted z and 9 as well.
        let digit = match c {
            97..=122 => c - 97,
            48..=57 => c - 48 + 25,
            _ => return -1,
        };
        id = id.wrapping_mul(BASE).wrapping_add(digit.into());
    }
    (id & i64::MAX as u64) as i64
}

#[no_mangle]
unsafe extern "C" fn rd_io_uid_encode(id: i64, out: *mut [u32; 19]) -> usize {
    let mut text = [0; 19];
    let len = encode(id, &mut text);
    unsafe { out.write(text) };
    len
}

#[no_mangle]
unsafe extern "C" fn rd_io_uid_decode(text: *const u32, len: usize) -> i64 {
    decode(unsafe { input(text, len) })
}

#[test]
fn uid_compatibility() {
    for (id, expected) in [
        (0, "uid://a"),
        (-1, "uid://<invalid>"),
        (8060368642360689600, "uid://dm3rdgs30kfci"),
        (i64::MAX, "uid://d4n4ub6itg400"),
    ] {
        let mut out = [0; 19];
        let len = encode(id, &mut out);
        assert!(out[..len]
            .iter()
            .copied()
            .eq(expected.bytes().map(u32::from)));
        assert_eq!(decode(&out[..len]), id);
    }
    assert_eq!(decode(&[]), -1);
    assert_eq!(decode(&[0; 10]), -1);
}

// Scene IDs use the same alphabet as resource IDs, least significant digit first.
#[no_mangle]
unsafe extern "C" fn rd_io_scene_id(seed: u32, out: *mut [u32; 5]) {
    let mut value = u64::from(seed);
    let chars = std::array::from_fn(|_| {
        let c = ALPHABET[(value % BASE) as usize];
        value /= BASE;
        u32::from(c)
    });
    unsafe { out.write(chars) };
}

#[no_mangle]
unsafe extern "C" fn rd_io_scene_id_valid(text: *const u32, len: usize) -> bool {
    unsafe { input(text, len) }
        .iter()
        .all(|&c| matches!(c,48..=57|65..=90|95|97..=122))
}
