//**************************************************************************
//  fuzzy.rs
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

use super::{input, StringRange};
use std::{ffi::c_void, ops::Range};

type Emit = extern "C" fn(*mut c_void, i32, i32);
fn candidate(
    token: &[u32],
    target: &[u32],
    offset: i32,
    budget: i32,
    exact: bool,
    runs: &mut Vec<Range<usize>>,
) -> bool {
    runs.clear();
    let mut from = if offset < 0 {
        (target.len() as i64 + i64::from(offset) - if exact { token.len() as i64 - 1 } else { 0 })
            as usize
    } else {
        offset as usize
    };
    if exact {
        if token.is_empty() {
            return false;
        }
        if let Some(i) = target
            .get(from..)
            .and_then(|rest| rest.windows(token.len()).position(|s| s == token))
        {
            runs.push(from + i..from + i + token.len());
            return true;
        }
        return false;
    }
    let mut misses = 0;
    for &c in token {
        let Some(i) = target
            .get(from..)
            .and_then(|rest| rest.iter().position(|&k| k == c))
        else {
            misses += 1;
            if misses > budget {
                return false;
            }
            continue;
        };
        let start = from + i;
        from = start + 1;
        match runs.last_mut() {
            Some(previous) if previous.end == start => previous.end = from,
            _ => runs.push(start..from),
        }
    }
    true
}

fn emit_runs(runs: &[Range<usize>], emit: Emit, context: *mut c_void) {
    for r in runs {
        emit(context, r.start as i32, r.len() as i32);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rd_fuzzy_match(
    token: *const u32,
    n: usize,
    target: *const u32,
    len: usize,
    offset: i32,
    budget: i32,
    exact: bool,
    emit: Emit,
    context: *mut c_void,
) -> bool {
    let mut runs = Vec::new();
    let ok = candidate(
        input(token, n),
        input(target, len),
        offset,
        budget,
        exact,
        &mut runs,
    );
    if ok {
        emit_runs(&runs, emit, context);
    }
    ok
}

fn boundary(c: Option<&u32>) -> bool {
    c.is_none_or(|&c| c < 128 && b"/\\-_. ".contains(&(c as u8)))
}

fn score(runs: &[Range<usize>], original: &[u32], target: &[u32], n: usize, dir: i32) -> i32 {
    let folded = runs
        .iter()
        .any(|r| original[r.clone()] != target[r.clone()]);
    let matched: usize = runs.iter().map(|r| r.len()).sum();
    let mut points = -20i64 * (n - matched) as i64 - if folded { 3 } else { 0 };
    for r in runs {
        let length = r.len() as i64;
        points += length * length * if r.start as i32 > dir { 2 } else { 1 };
        if boundary(r.start.checked_sub(1).and_then(|i| original.get(i)))
            || boundary(original.get(r.end))
        {
            points += 4;
        }
        if r.start as i32 - 1 == dir {
            points += 4;
        }
        if r.len() == n {
            points += 100;
        }
    }
    points.clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

#[no_mangle]
pub unsafe extern "C" fn rd_fuzzy_best(
    token: *const u32,
    n: usize,
    target: *const u32,
    original: *const u32,
    len: usize,
    mut offset: i32,
    budget: i32,
    exact: bool,
    dir: i32,
    used: *const StringRange,
    used_len: usize,
    emit: Emit,
    context: *mut c_void,
    out_score: *mut i32,
) -> bool {
    let (token, target, original, used) = (
        input(token, n),
        input(target, len),
        input(original, len),
        input(used, used_len),
    );
    let mut runs = Vec::new();
    let mut best = Vec::new();
    let mut best_score = None;
    while candidate(token, target, offset, budget, exact, &mut runs) {
        let extent = runs.first().zip(runs.last()).map(|(a, b)| a.start..b.end);
        let overlaps = extent.as_ref().is_some_and(|r| {
            used.iter()
                .any(|u| u.start < (r.end as i32) && (r.start as i32) < u.start + u.len)
        });
        if !overlaps {
            let points = score(&runs, original, target, n, dir);
            if best_score.is_none_or(|old| points > old) {
                best_score = Some(points);
                best.clone_from(&runs);
            }
        }
        let Some(range) = extent else {
            break;
        };
        offset = range.start as i32 + 1;
    }
    if let Some(points) = best_score {
        out_score.write(points);
        emit_runs(&best, emit, context);
        true
    } else {
        false
    }
}
