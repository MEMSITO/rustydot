//**************************************************************************
//  words.rs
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

use super::{input, numeric::digit, search::rd_string_lower, write_output, Output};
use std::ffi::c_void;

#[repr(C)]
struct CharRange {
    start: u32,
    end: u32,
}

// Borrow the engine's generated Unicode property tables. An absent table
// selects ASCII identifier rules.
#[repr(C)]
pub struct CharRanges {
    data: *const CharRange,
    count: usize,
}

impl CharRanges {
    unsafe fn ranges(&self) -> &[CharRange] {
        input(self.data, self.count)
    }
}

fn contains(ranges: &[CharRange], c: u32) -> bool {
    let i = ranges.partition_point(|r| r.end < c);
    ranges.get(i).is_some_and(|r| r.start <= c)
}

#[derive(Clone, Copy, PartialEq)]
enum Category {
    Digit,
    Upper,
    Lower,
    Other,
}

fn category(c: u32, upper: &[CharRange], lower: &[CharRange]) -> Category {
    if digit(c) {
        Category::Digit
    } else if contains(upper, c) {
        Category::Upper
    } else if contains(lower, c) {
        Category::Lower
    } else {
        Category::Other
    }
}

fn word_separator(c: u32) -> bool {
    // Match char_utils.h, including zero-width space and the nonbreaking hyphen.
    matches!(c, 9..=13 | 32 | 45 | 95 | 0x85 | 0xa0 | 0x1680 | 0x2000..=0x200b | 0x2010 | 0x2011 | 0x2028 | 0x2029 | 0x202f | 0x205f | 0x3000)
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_separate_words(
    src: *const u32,
    len: usize,
    upper: CharRanges,
    lower: CharRanges,
    output: Output,
    context: *mut c_void,
) {
    use Category::*;
    let text = input(src, len);
    let (upper, lower) = (upper.ranges(), lower.ranges());
    let mut categories = text
        .iter()
        .map(|&c| (c, category(c, upper, lower)))
        .peekable();
    let mut previous = Other;
    let mut result = Vec::with_capacity(len);
    while let Some((c, current)) = categories.next() {
        let boundary = match (previous, current) {
            (Lower, Upper) | (Upper | Lower, Digit) => true,
            (Digit, Lower | Upper) | (Upper, Upper) => {
                matches!(categories.peek(), Some((_, Lower)))
            }
            _ => false,
        };
        if boundary {
            result.push(32);
        }
        result.push(if word_separator(c) {
            32
        } else {
            rd_string_lower(c)
        });
        previous = current;
    }
    write_output(output, context, &result);
}

fn continues(c: u32, ranges: &[CharRange]) -> bool {
    if ranges.is_empty() {
        c == u32::from(b'_') || u8::try_from(c).is_ok_and(|b| b.is_ascii_alphanumeric())
    } else {
        contains(ranges, c)
    }
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_valid_identifier(
    src: *const u32,
    len: usize,
    start: CharRanges,
    cont: CharRanges,
) -> bool {
    let Some((&first, rest)) = input(src, len).split_first() else {
        return false;
    };
    let (start, cont) = (start.ranges(), cont.ranges());
    let valid_start = if start.is_empty() {
        !digit(first) && continues(first, cont)
    } else {
        contains(start, first)
    };
    valid_start && rest.iter().all(|&c| continues(c, cont))
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_validate_identifier(
    src: *const u32,
    len: usize,
    start: CharRanges,
    cont: CharRanges,
    output: Output,
    context: *mut c_void,
) {
    let text = input(src, len);
    let (start, cont) = (start.ranges(), cont.ranges());
    let prefix = text.first().is_none_or(|&c| {
        if start.is_empty() {
            digit(c)
        } else {
            !contains(start, c)
        }
    });
    let mut dst = output(context, len + usize::from(prefix));
    if dst.is_null() {
        return;
    }
    if prefix {
        dst.write(u32::from(b'_'));
        dst = dst.add(1);
    }
    for &c in text {
        dst.write(if continues(c, cont) {
            c
        } else {
            u32::from(b'_')
        });
        dst = dst.add(1);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_valid_unicode(src: *const u32, len: usize) -> bool {
    input(src, len).iter().all(|&c| char::from_u32(c).is_some())
}
