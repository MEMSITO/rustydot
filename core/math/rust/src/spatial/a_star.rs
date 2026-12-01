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

//
// a_star.cpp
//
// This file is part of:
// RUSTYDOT ENGINE
// https://godotengine.org
//
// Copyright (c) 2026-present Rustydot Engine contributors
// (see RUSTYDOT_AUTHORS.md)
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
//

use crate::math_defs::Real;
use std::{collections::HashMap, ffi::c_void};
type Point = *mut c_void;
#[repr(C)]
pub struct Callbacks {
    enabled: unsafe extern "C" fn(Point, Point) -> bool,
    neighbors: unsafe extern "C" fn(Point, Point) -> usize,
    neighbor: unsafe extern "C" fn(Point, Point, usize) -> Point,
    edge: unsafe extern "C" fn(Point, Point, Point, *mut Real) -> bool,
    estimate: unsafe extern "C" fn(Point, Point, Point) -> Real,
    compute: unsafe extern "C" fn(Point, Point, Point) -> Real,
    previous: unsafe extern "C" fn(Point, Point, Point),
}
#[derive(Clone, Copy)]
struct Score { g: Real, f: Real, h: Real, closed: bool }
fn worse(a: Score, b: Score) -> bool {
    if a.f > b.f { true } else if a.f < b.f { false } else { a.g < b.g }
}
// Binary heap, using the same comparison and sift-up/down strategy as the
// original SortPoints heap. Keep neighbors in their C++ iteration order.
fn push_up(heap: &mut [Point], scores: &HashMap<Point, Score>, mut i: usize, top: usize, p: Point) {
    while i > top {
        let parent = (i - 1) / 2;
        if !worse(scores[&heap[parent]], scores[&p]) { break; }
        heap[i] = heap[parent]; i = parent;
    }
    heap[i] = p;
}
fn pop(heap: &mut Vec<Point>, scores: &HashMap<Point, Score>) {
    let p = heap.pop().unwrap();
    let n = heap.len();
    if n == 0 { return; }
    let mut hole = 0;
    let mut child = 2;
    while child < n {
        if worse(scores[&heap[child]], scores[&heap[child-1]]) { child -= 1; }
        heap[hole] = heap[child]; hole = child; child = 2 * (hole + 1);
    }
    if child == n { heap[hole] = heap[child-1]; hole = child-1; }
    push_up(heap, scores, hole, 0, p);
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn heap_prioritizes_low_f_then_high_g() {
        let a=1usize as Point; let b=2usize as Point; let c=3usize as Point;
        let mut s=HashMap::new();
        s.insert(a,Score{g:1.0,f:3.0,h:2.0,closed:false});
        s.insert(b,Score{g:2.0,f:3.0,h:1.0,closed:false});
        s.insert(c,Score{g:1.0,f:2.0,h:1.0,closed:false});
        let mut heap=vec![];
        for p in [a,b,c] { heap.push(p); let i=heap.len()-1; push_up(&mut heap,&s,i,0,p); }
        assert_eq!(heap[0],c); pop(&mut heap,&s); assert_eq!(heap[0],b); pop(&mut heap,&s); assert_eq!(heap[0],a);
    }
    struct Graph {
        edges: [Vec<usize>;4], enabled:[bool;4], weights:[Real;4], prev:[usize;4], filter:bool,
    }
    fn id(p:Point)->usize {p as usize-1}
    fn point(i:usize)->Point {(i+1) as Point}
    unsafe fn graph<'a>(p:Point)->&'a mut Graph {&mut *(p as *mut Graph)}
    unsafe extern "C" fn enabled(c:Point,p:Point)->bool {graph(c).enabled[id(p)]}
    unsafe extern "C" fn count(c:Point,p:Point)->usize {graph(c).edges[id(p)].len()}
    unsafe extern "C" fn neighbor(c:Point,p:Point,i:usize)->Point {point(graph(c).edges[id(p)][i])}
    unsafe extern "C" fn edge(c:Point,p:Point,q:Point,w:*mut Real)->bool {
        let g=graph(c); *w=g.weights[id(q)]; g.enabled[id(q)]&&!(g.filter&&id(p)==0&&id(q)==1)
    }
    unsafe extern "C" fn estimate(_:Point,p:Point,q:Point)->Real {if p==q {0.0}else{1.0}}
    unsafe extern "C" fn cost(_:Point,_:Point,_:Point)->Real {1.0}
    unsafe extern "C" fn previous(c:Point,p:Point,q:Point) {graph(c).prev[id(p)]=id(q);}
    fn run(g:&mut Graph,partial:bool)->(bool,Point) {
        let callbacks=Callbacks{enabled,neighbors:count,neighbor,edge,estimate,compute:cost,previous};
        let mut closest=std::ptr::null_mut();
        let found=unsafe {godot_astar_solve(g as *mut Graph as Point,&callbacks,point(0),point(3),partial,&mut closest)};
        (found,closest)
    }
    fn fixture()->Graph {Graph{edges:[vec![1,2],vec![3],vec![3],vec![]],enabled:[true;4],weights:[1.0,1.0,5.0,1.0],prev:[usize::MAX;4],filter:false}}
    #[test] fn weighted_directed_path_and_repeat() {
        let mut g=fixture();assert_eq!(run(&mut g,false),(true,point(3)));assert_eq!(g.prev[3],1);
        g.weights[1]=10.0;assert!(run(&mut g,false).0);assert_eq!(g.prev[3],2);
    }
    #[test] fn disabled_and_partial() {
        let mut g=fixture();g.enabled[3]=false;assert_eq!(run(&mut g,false),(false,std::ptr::null_mut()));
        // Equal heuristic for all reachable points: start wins via lower g score.
        assert_eq!(run(&mut g,true),(false,point(0)));g.enabled[0]=false;assert_eq!(run(&mut g,true),(false,std::ptr::null_mut()));
    }
    #[test] fn filter_callback() {let mut g=fixture();g.filter=true;assert!(run(&mut g,false).0);assert_eq!(g.prev[3],2);}
}

#[path = "../ffi/a_star.rs"]
pub mod ffi;
pub use self::ffi::*;


/// Search a graph whose ordered adjacency can be obtained as a batch. The
/// graph's handles are opaque and are never dereferenced by the safe solver.
fn solve(begin:Point,end:Point,partial:bool,closest:&mut Point,
    mut enabled:impl FnMut(Point)->bool,mut neighbors:impl FnMut(Point)->Vec<Point>,
    mut edge:impl FnMut(Point,Point,&mut Real)->bool,mut estimate:impl FnMut(Point,Point)->Real,
    mut compute:impl FnMut(Point,Point)->Real,mut previous:impl FnMut(Point,Point))->bool {
    *closest = std::ptr::null_mut();
    if !enabled(begin) { return false; }
    if begin == end { return true; }
    if !enabled(end) && !partial { return false; }
    let mut scores = HashMap::new();
    let f = estimate(begin,end);
    let h = estimate(begin,end); // original calls twice
    scores.insert(begin,Score{g:0.0,f,h,closed:false});
    let mut heap = vec![begin];
    while !heap.is_empty() {
        let p = heap[0]; let ps = scores[&p];
        if (*closest).is_null() || { let c = scores[&*closest]; c.h > ps.h || (c.h >= ps.h && c.g > ps.g) } { *closest=p; }
        if p == end { return true; }
        pop(&mut heap,&scores);
        scores.get_mut(&p).unwrap().closed=true;
        for e in neighbors(p) {
            if e.is_null() || scores.get(&e).map_or(false,|s|s.closed) { continue; }
            let mut weight=1.0;
            if !edge(p,e,&mut weight) { continue; }
            let g=ps.g+compute(p,e)*weight;
            let existing=scores.get(&e);
            if existing.map_or(false,|s|g>=s.g) { continue; }
            let index=if existing.is_none() { heap.push(e); heap.len()-1 } else {
                // An already-open point is in the heap exactly once.
                match heap.iter().position(|&x|x==e) { Some(i)=>i, None=>continue }
            };
            previous(e,p);
            let f=g+estimate(e,end);
            scores.insert(e,Score{g,f,h:f-g,closed:false});
            push_up(&mut heap,&scores,index,0,e);
        }
    }
    false
}


#[cfg(test)]
mod bulk_tests {
    use super::*;
    #[test]
    fn ordered_adjacency_and_partial_path() {
        let a=1usize as Point;let b=2usize as Point;let c=3usize as Point;let d=4usize as Point;
        let mut closest=std::ptr::null_mut();let mut prev=HashMap::new();
        let found=solve(a,d,false,&mut closest,|_|true,|p|if p==a {vec![b,c]}else if p==b||p==c {vec![d]}else{vec![]},
            |_,_,_|true,|_,_|0.0,|_,_|1.0,|p,q|{prev.insert(p,q);});
        assert!(found);assert_eq!(closest,a);assert_eq!(prev[&d],b);
    }
}
