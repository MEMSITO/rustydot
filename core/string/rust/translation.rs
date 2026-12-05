//**************************************************************************
//  translation.rs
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
use std::ffi::{c_char, c_void, CStr};

const ACCENTS: [&str; 52] = [
    "Å", "ß", "Ç", "Ð", "É", "F́", "Ĝ", "Ĥ", "Ĩ", "Ĵ", "ĸ", "Ł", "Ḿ", "й", "Ö", "Ṕ", "Q́", "Ř", "Ŝ",
    "Ŧ", "Ũ", "Ṽ", "Ŵ", "X́", "Ÿ", "Ž", "á", "ḅ", "ć", "d́", "é", "f́", "ǵ", "h̀", "í", "ǰ", "ḱ", "ł",
    "m̀", "ή", "ô", "ṕ", "q́", "ŕ", "š", "ŧ", "ü", "ṽ", "ŵ", "x́", "ý", "ź",
];

#[no_mangle]
pub unsafe extern "C" fn rd_string_pseudolocalize(
    src: *const u32,
    len: usize,
    mask: bool,
    double_vowels: bool,
    accents: bool,
    bidi: bool,
    skip: bool,
    output: Output,
    context: *mut c_void,
) {
    let text = input(src, len);
    let mut result = Vec::with_capacity(len);
    const RTL: u32 = 0x202e;
    const POP: u32 = 0x202c;
    if bidi {
        result.push(RTL);
    }
    let mut i = 0;
    while i < len {
        let c = text[i];
        let placeholder = skip
            && c == 37
            && text
                .get(i + 1)
                .is_some_and(|&k| k < 128 && b"scdoxXf".contains(&(k as u8)));
        if placeholder {
            if bidi {
                result.push(POP);
            }
            result.extend_from_slice(&text[i..i + 2]);
            if bidi {
                result.push(RTL);
            }
            i += 2;
            continue;
        }
        i += 1;
        let c = if mask { 42 } else { c };
        if bidi && c == 10 {
            result.extend([POP, 10, RTL]);
            continue;
        }
        let copies = if double_vowels && c < 128 && b"AEIOUaeiou".contains(&(c as u8)) {
            2
        } else {
            1
        };
        let accent = match c {
            65..=90 => Some(c - 65),
            97..=122 => Some(c - 97 + 26),
            _ => None,
        };
        for _ in 0..copies {
            if let Some(index) = accent.filter(|_| accents) {
                result.extend(ACCENTS[index as usize].chars().map(u32::from));
            } else {
                result.push(c);
            }
        }
    }
    if bidi {
        result.push(POP);
    }
    write_output(output, context, &result);
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_localize_digits(
    text: *mut u32,
    len: usize,
    digits: *const u32,
    parse: bool,
) {
    let alphabet = input(digits, 11);
    if len == 0 {
        return;
    }
    for c in std::slice::from_raw_parts_mut(text, len) {
        if parse {
            if *c == alphabet[10] {
                *c = 46;
            } else if let Some(i) = alphabet[..10].iter().position(|v| v == c) {
                *c = 48 + i as u32;
            }
        } else {
            match *c {
                48..=57 => *c = alphabet[(*c - 48) as usize],
                44 | 46 => *c = alphabet[10],
                _ => {}
            }
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rd_translation_hash(seed: u32, text: *const c_char) -> u32 {
    translation_hash(seed, CStr::from_ptr(text).to_bytes())
}

fn translation_hash(seed: u32, text: &[u8]) -> u32 {
    const PRIME: u32 = 0x1000193;
    text.iter()
        .fold(if seed == 0 { PRIME } else { seed }, |h, &c| {
            h.wrapping_mul(PRIME) ^ u32::from(c)
        })
}

#[repr(C)]
pub struct TranslationEntry {
    key: *const c_char,
    offset: u32,
    compressed_size: u32,
    original_size: u32,
}

#[no_mangle]
pub unsafe extern "C" fn rd_translation_build_index(
    entries: *const TranslationEntry,
    count: usize,
    hash_table: *mut i32,
    bucket_count: usize,
    allocate: extern "C" fn(*mut c_void, usize) -> *mut i32,
    context: *mut c_void,
) -> bool {
    use std::collections::HashSet;
    if count == 0 || bucket_count == 0 {
        return false;
    }
    let mut buckets = vec![Vec::new(); bucket_count];
    let mut keys = HashSet::with_capacity(count);
    for entry in input(entries, count) {
        let key = CStr::from_ptr(entry.key).to_bytes();
        if !keys.insert(key) {
            return false;
        }
        let index = translation_hash(0, key) as usize % bucket_count;
        buckets[index].push((key, entry));
    }

    // Each nonempty bucket stores its length and seed, then four words per entry.
    let occupied = buckets.iter().filter(|b| !b.is_empty()).count();
    let words = count
        .saturating_mul(4)
        .saturating_add(occupied.saturating_mul(2));
    if words > i32::MAX as usize {
        return false;
    }
    let dst = allocate(context, words);
    if dst.is_null() {
        return false;
    }
    let mut offset = 0;
    let mut slots = HashSet::new();
    for (i, bucket) in buckets.into_iter().enumerate() {
        if bucket.is_empty() {
            hash_table.add(i).write(-1);
            continue;
        }
        // Use the first seed that gives every key a distinct slot. Emit entries
        // in insertion order to preserve the serialized OptimizedTranslation format.
        let seed = (1..=u32::MAX).find(|&seed| {
            slots.clear();
            bucket
                .iter()
                .all(|(key, _)| slots.insert(translation_hash(seed, key)))
        });
        let Some(seed) = seed else {
            return false;
        };
        hash_table.add(i).write(offset as i32);
        dst.add(offset).write(bucket.len() as i32);
        dst.add(offset + 1).write(seed as i32);
        offset += 2;
        for (key, entry) in bucket {
            let record = [
                translation_hash(seed, key),
                entry.offset,
                entry.compressed_size,
                entry.original_size,
            ];
            std::ptr::copy_nonoverlapping(record.as_ptr().cast::<i32>(), dst.add(offset), 4);
            offset += 4;
        }
    }
    true
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_plural_parts(
    src: *const u32,
    len: usize,
    condition: &mut super::StringRange,
    when_true: &mut super::StringRange,
    when_false: &mut super::StringRange,
) -> bool {
    const OPEN: u32 = b'(' as u32;
    const CLOSE: u32 = b')' as u32;
    const QUESTION: u32 = b'?' as u32;
    const COLON: u32 = b':' as u32;
    let mut text = input(src, len);
    let mut offset = 0;
    // Strip enclosing pairs only when the closing paren belongs to the first.
    while text.first() == Some(&OPEN) && text.last() == Some(&CLOSE) {
        let mut depth = 0;
        if !text[1..text.len() - 1].iter().all(|&c| {
            match c {
                OPEN => depth += 1,
                CLOSE => depth -= 1,
                _ => {}
            }
            depth >= 0
        }) || depth != 0
        {
            break;
        }
        text = &text[1..text.len() - 1];
        offset += 1;
    }
    let range = |start: usize, end: usize| super::StringRange {
        start: (offset + start) as i32,
        len: (end - start) as i32,
    };
    *condition = range(0, text.len());
    let mut parentheses = 0;
    let mut nested = 0;
    let mut question = None;
    for (i, &c) in text.iter().enumerate() {
        match c {
            OPEN => parentheses += 1,
            CLOSE => parentheses -= 1,
            QUESTION if parentheses == 0 => {
                if question.is_none() {
                    question = Some(i);
                } else {
                    nested += 1;
                }
            }
            COLON if parentheses == 0 && question.is_some() => {
                if nested > 0 {
                    nested -= 1;
                    continue;
                }
                let mark = question.unwrap();
                *condition = range(0, mark);
                *when_true = range(mark + 1, i);
                *when_false = range(i + 1, text.len());
                return true;
            }
            _ => {}
        }
    }
    false
}
