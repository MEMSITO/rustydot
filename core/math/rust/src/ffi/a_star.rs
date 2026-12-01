//**************************************************************************
//  a_star.rs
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

//! C ABI adapter for the a_star module.

use super::*;

/// # Safety
/// All handles and callbacks must remain valid throughout the synchronous call.
/// Callbacks must not remove points or recursively run pathfinding on this object.
#[no_mangle]
pub unsafe extern "C" fn godot_astar_solve(ctx: Point, cb: *const Callbacks, begin: Point, end: Point, partial: bool, closest: *mut Point) -> bool {
    let cb = &*cb;
    *closest = std::ptr::null_mut();
    if !(cb.enabled)(ctx,begin) { return false; }
    if begin == end { return true; }
    if !(cb.enabled)(ctx,end) && !partial { return false; }
    let mut scores = HashMap::new();
    let f = (cb.estimate)(ctx,begin,end);
    let h = (cb.estimate)(ctx,begin,end); // original calls twice
    scores.insert(begin,Score{g:0.0,f,h,closed:false});
    let mut heap = vec![begin];
    while !heap.is_empty() {
        let p = heap[0]; let ps = scores[&p];
        if (*closest).is_null() || { let c = scores[&*closest]; c.h > ps.h || (c.h >= ps.h && c.g > ps.g) } { *closest=p; }
        if p == end { return true; }
        pop(&mut heap,&scores);
        scores.get_mut(&p).unwrap().closed=true;
        let n=(cb.neighbors)(ctx,p);
        for i in 0..n {
            let e=(cb.neighbor)(ctx,p,i);
            if e.is_null() || scores.get(&e).map_or(false,|s|s.closed) { continue; }
            let mut weight=1.0;
            if !(cb.edge)(ctx,p,e,&mut weight) { continue; }
            let g=ps.g+(cb.compute)(ctx,p,e)*weight;
            let existing=scores.get(&e);
            if existing.map_or(false,|s|g>=s.g) { continue; }
            let index=if existing.is_none() { heap.push(e); heap.len()-1 } else {
                // An already-open point is in the heap exactly once.
                match heap.iter().position(|&x|x==e) { Some(i)=>i, None=>continue }
            };
            (cb.previous)(ctx,e,p);
            let f=g+(cb.estimate)(ctx,e,end);
            scores.insert(e,Score{g,f,h:f-g,closed:false});
            push_up(&mut heap,&scores,index,0,e);
        }
    }
    false
}

// An alternative entry point for graph AStar (not JPS): fetch the neighbors
// in one ordered batch. The old ABI remains available for lazy grid jumping.
type BulkNeighbors = unsafe extern "C" fn(Point, Point, *mut *const Point) -> usize;

/// # Safety
/// Same contract as godot_astar_solve. The returned neighbor buffer must
/// remain readable until copied, and the callback must return its exact size.
#[no_mangle]
pub unsafe extern "C" fn godot_astar_solve_bulk(ctx: Point, cb: *const Callbacks, bulk: BulkNeighbors,
    begin: Point, end: Point, partial: bool, closest: *mut Point) -> bool {
    let cb = &*cb;
    solve(begin,end,partial,&mut *closest,
        |p| (cb.enabled)(ctx,p),
        |p| {let mut data=std::ptr::null();let n=bulk(ctx,p,&mut data);
            if n==0 {Vec::new()} else {std::slice::from_raw_parts(data,n).to_vec()}},
        |p,e,w| (cb.edge)(ctx,p,e,w),
        |p,e| (cb.estimate)(ctx,p,e),
        |p,e| (cb.compute)(ctx,p,e),
        |p,e| (cb.previous)(ctx,p,e))
}
