//**************************************************************************
//  loader.rs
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

use super::c_void;

// Library candidates only replace a less specific match. Dependency and
// include/exclude lists instead accept the first complete match.
#[no_mangle]
extern "C" fn godot_extension_match_tags(
    count: usize,
    best: usize,
    require_more: bool,
    ctx: *mut c_void,
    matches: extern "C" fn(*mut c_void, usize) -> bool,
) -> bool {
    (!require_more || count > best) && (0..count).all(|i| matches(ctx, i))
}

#[no_mangle]
extern "C" fn godot_extension_allowed(
    includes: usize,
    excludes: usize,
    ctx: *mut c_void,
    matches: extern "C" fn(*mut c_void, bool, usize) -> bool,
) -> bool {
    (includes == 0 || (0..includes).any(|i| matches(ctx, true, i)))
        && !(0..excludes).any(|i| matches(ctx, false, i))
}

fn version(parts: &[i32], maximum: bool) -> [u32; 3] {
    let mut result = [if maximum { 9999 } else { 0 }; 3];
    for (part, &value) in result.iter_mut().zip(parts) {
        if value >= 0 {
            *part = value as u32;
        }
    }
    result
}

// A missing or negative component is a wildcard on the corresponding side.
#[no_mangle]
unsafe extern "C" fn godot_extension_version(
    parts: *const i32,
    count: usize,
    maximum: bool,
    engine: &[u32; 3],
    out: &mut [u32; 3],
) -> i32 {
    let parts = if count == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(parts, count)
    };
    *out = version(parts, maximum);
    if !maximum && *out < [4, 1, 0] {
        return -1;
    }
    i32::from(if maximum {
        *engine > *out
    } else {
        *engine < *out
    })
}

#[test]
fn version_bounds() {
    let check = |parts: &[i32], maximum| unsafe {
        godot_extension_version(
            parts.as_ptr(),
            parts.len(),
            maximum,
            &[4, 8, 1],
            &mut [0; 3],
        )
    };
    assert_eq!(version(&[4, -1], true), [4, 9999, 9999]);
    assert_eq!(version(&[4, 2, -1, 1], false), [4, 2, 0]);
    assert_eq!(check(&[4, 0, 99], false), -1);
    assert_eq!(check(&[4, 8], true), 0);
    assert_eq!(check(&[4, 8, 0], true), 1);
    assert_eq!(check(&[4, 8, 1], false), 0);
    assert_eq!(check(&[4, 8, 2], false), 1);
}

#[test]
fn feature_priority_and_filters() {
    extern "C" fn match_tag(_: *mut c_void, index: usize) -> bool {
        index < 2
    }
    extern "C" fn match_group(_: *mut c_void, include: bool, index: usize) -> bool {
        index == usize::from(include)
    }
    let ctx = std::ptr::null_mut();
    assert!(godot_extension_match_tags(2, 1, true, ctx, match_tag));
    assert!(!godot_extension_match_tags(2, 2, true, ctx, match_tag));
    assert!(!godot_extension_match_tags(3, 1, true, ctx, match_tag));
    assert!(godot_extension_allowed(0, 0, ctx, match_group));
    assert!(!godot_extension_allowed(1, 0, ctx, match_group));
    assert!(godot_extension_allowed(2, 0, ctx, match_group));
    assert!(!godot_extension_allowed(2, 1, ctx, match_group));
}
