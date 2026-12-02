//**************************************************************************
//  disjoint_set.rs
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

//! Union by rank with path compression. Keys and allocator stay in the C++ template.
#[derive(Default, Debug)]
pub struct DisjointSet {
    parents: Vec<usize>,
    ranks: Vec<u32>,
}

impl DisjointSet {
    pub fn insert(&mut self) -> usize {
        let id = self.parents.len();
        self.parents.push(id);
        self.ranks.push(0);
        id
    }

    pub fn is_root(&self, id: usize) -> bool {
        self.parents.get(id) == Some(&id)
    }

    pub fn find(&mut self, id: usize) -> Option<usize> {
        if id >= self.parents.len() {
            return None;
        }
        let mut root = id;
        while self.parents[root] != root {
            root = self.parents[root];
        }
        let mut current = id;
        while current != root {
            let parent = self.parents[current];
            self.parents[current] = root;
            current = parent;
        }
        Some(root)
    }

    pub fn union(&mut self, left: usize, right: usize) -> Option<usize> {
        let mut x = self.find(left)?;
        let mut y = self.find(right)?;
        if x == y { return Some(x); }
        if self.ranks[x] < self.ranks[y] { core::mem::swap(&mut x, &mut y); }
        self.parents[y] = x;
        if self.ranks[x] == self.ranks[y] { self.ranks[x] += 1; }
        Some(x)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn union_rank_ties_and_compression() {
        let mut s = DisjointSet::default();
        for i in 0..5 { assert_eq!(s.insert(), i); }
        assert_eq!(s.union(1, 0), Some(1));
        assert_eq!(s.union(3, 2), Some(3));
        assert_eq!(s.union(3, 1), Some(3));
        assert_eq!(s.find(0), Some(3));
        assert_eq!(s.parents[0], 3);
        assert!(s.is_root(4));
        assert!(!s.is_root(1));
        assert_eq!(s.find(99), None);
    }
}

#[path = "../ffi/disjoint_set.rs"]
pub mod ffi;
