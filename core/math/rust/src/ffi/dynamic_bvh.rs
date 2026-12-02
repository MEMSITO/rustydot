//**************************************************************************
//  dynamic_bvh.rs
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

/**************************************************************************/
/*  dynamic_bvh.h                                                         */
/**************************************************************************/
/*                         This file is part of:                          */
/*                             RUSTYDOT ENGINE                            */
/*                        https://godotengine.org                         */
/**************************************************************************/
/* Copyright (c) 2026-present Rustydot Engine contributors                */
/*                                          (see RUSTYDOT_AUTHORS.md)     */
/* Copyright (c) 2014-present Godot Engine contributors (see AUTHORS.md). */
/* Copyright (c) 2007-2014 Juan Linietsky, Ariel Manzur.                  */
/*                                                                        */
/* Permission is hereby granted, free of charge, to any person obtaining  */
/* a copy of this software and associated documentation files (the        */
/* "Software"), to deal in the Software without restriction, including    */
/* without limitation the rights to use, copy, modify, merge, publish,    */
/* distribute, sublicense, and/or sell copies of the Software, and to     */
/* permit persons to whom the Software is furnished to do so, subject to  */
/* the following conditions:                                              */
/*                                                                        */
/* The above copyright notice and this permission notice shall be         */
/* included in all copies or substantial portions of the Software.        */
/*                                                                        */
/* THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,        */
/* EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF     */
/* MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. */
/* IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY   */
/* CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,   */
/* TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE      */
/* SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.                 */
/**************************************************************************/

// Based on bullet Dbvh

/*
Bullet Continuous Collision Detection and Physics Library
Copyright (c) 2003-2013 Erwin Coumans  http://bulletphysics.org

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/

// DynamicBVH implementation by Nathanael Presson
// The DynamicBVH class implements a fast dynamic bounding volume tree based on axis aligned bounding boxes (aabb tree).


//! C ABI adapter for the dynamic_bvh module.

use super::*;

unsafe fn volume(min: *const Vector3, max: *const Vector3) -> Volume { Volume { min: *min, max: *max } }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_bvh_contains(amin: *const Vector3, amax: *const Vector3, bmin: *const Vector3, bmax: *const Vector3) -> bool { volume(amin,amax).contains(volume(bmin,bmax)) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_bvh_intersects(amin: *const Vector3, amax: *const Vector3, bmin: *const Vector3, bmax: *const Vector3) -> bool { volume(amin,amax).intersects(volume(bmin,bmax)) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_bvh_merge(amin: *const Vector3, amax: *const Vector3, bmin: *const Vector3, bmax: *const Vector3, lo: *mut Vector3, hi: *mut Vector3) { let v=volume(amin,amax).merge(volume(bmin,bmax)); *lo=v.min; *hi=v.max; }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_bvh_size(amin: *const Vector3, amax: *const Vector3) -> Real { volume(amin,amax).size() }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_bvh_proximity(amin: *const Vector3, amax: *const Vector3, bmin: *const Vector3, bmax: *const Vector3) -> Real { volume(amin,amax).proximity(volume(bmin,bmax)) }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_bvh_select(amin: *const Vector3, amax: *const Vector3, bmin: *const Vector3, bmax: *const Vector3, cmin: *const Vector3, cmax: *const Vector3, tie: *mut u32) -> i32 { volume(amin,amax).select(volume(bmin,bmax),volume(cmin,cmax),&mut *tie) }


use std::ffi::c_void;
type AllocateNode = unsafe extern "C" fn(*mut c_void, *mut TreeNode, *const Vector3, *const Vector3) -> *mut TreeNode;
type FreeNode = unsafe extern "C" fn(*mut c_void, *mut TreeNode);

unsafe fn child_index(node: *mut TreeNode) -> usize {
    usize::from((*(*node).parent).children[1] == node)
}
unsafe fn leaf(node: *mut TreeNode) -> bool { (*node).children[1].is_null() }
unsafe fn branch(ctx: *mut c_void, alloc: AllocateNode, parent: *mut TreeNode, left: *mut TreeNode, right: *mut TreeNode, volume: Volume) -> *mut TreeNode {
    let node = alloc(ctx, parent, &volume.min, &volume.max);
    (*node).children = [left, right];
    (*left).parent = node;
    (*right).parent = node;
    node
}

/// # Safety
/// All nodes must belong to a valid engine tree. The allocator returns a new
/// live node, and must not re-enter the same tree. No Rust references to nodes
/// survive allocation, deletion or a topology update.
#[no_mangle]
pub unsafe extern "C" fn godot_dynamic_bvh_insert(ctx: *mut c_void, mut root: *mut TreeNode, mut start: *mut TreeNode,
    inserted: *mut TreeNode, tie: *mut u32, alloc: AllocateNode) -> *mut TreeNode {
    if root.is_null() {
        (*inserted).parent = std::ptr::null_mut();
        return inserted;
    }
    while !leaf(start) {
        let [left, right] = (*start).children;
        let index = (*inserted).volume.select((*left).volume, (*right).volume, &mut *tie) as usize;
        start = (*start).children[index];
    }
    let mut parent = (*start).parent;
    let slot = if parent.is_null() { 0 } else { child_index(start) };
    let volume = (*inserted).volume.merge((*start).volume);
    let mut node = branch(ctx, alloc, parent, start, inserted, volume);
    if parent.is_null() { root = node; }
    else {
        (*parent).children[slot] = node;
        loop {
            if (*parent).volume.contains((*node).volume) { break; }
            let [left, right] = (*parent).children;
            (*parent).volume = (*left).volume.merge((*right).volume);
            node = parent;
            parent = (*node).parent;
            if parent.is_null() { break; }
        }
    }
    root
}

/// # Safety
/// root is a writable pointer to a valid tree root; removed is a live leaf in it.
/// The callback releases only the detached parent, never the leaf itself.
#[no_mangle]
pub unsafe extern "C" fn godot_dynamic_bvh_remove(ctx: *mut c_void, root: *mut *mut TreeNode, removed: *mut TreeNode, free: FreeNode) -> *mut TreeNode {
    if *root == removed { *root = std::ptr::null_mut(); return *root; }
    let parent = (*removed).parent;
    let mut grand = (*parent).parent;
    let sibling = (*parent).children[1 - child_index(removed)];
    if grand.is_null() {
        *root = sibling;
        (*sibling).parent = std::ptr::null_mut();
        free(ctx, parent);
        return sibling;
    }
    let slot = child_index(parent);
    (*grand).children[slot] = sibling;
    (*sibling).parent = grand;
    free(ctx, parent);
    while !grand.is_null() {
        let before = (*grand).volume;
        let [left, right] = (*grand).children;
        (*grand).volume = (*left).volume.merge((*right).volume);
        if before == (*grand).volume { break; }
        grand = (*grand).parent;
    }
    if grand.is_null() { *root } else { grand }
}

unsafe fn bottom_up(ctx: *mut c_void, leaves: &mut [*mut TreeNode], alloc: AllocateNode) -> *mut TreeNode {
    let mut count = leaves.len();
    let mut volumes: Vec<Volume> = leaves.iter().map(|&node| (*node).volume).collect();
    while count > 1 {
        let (i,j) = best_merge_pair(&volumes[..count]).unwrap();
        let vol = volumes[i].merge(volumes[j]);
        let node = branch(ctx, alloc, std::ptr::null_mut(), leaves[i], leaves[j], vol);
        leaves[i] = node; volumes[i] = vol;
        leaves[j] = leaves[count-1]; volumes[j] = volumes[count-1];
        count -= 1;
    }
    leaves[0]
}
unsafe fn top_down(ctx: *mut c_void, leaves: &mut [*mut TreeNode], threshold: usize, alloc: AllocateNode) -> *mut TreeNode {
    let count = leaves.len();
    if count <= threshold { return bottom_up(ctx, leaves, alloc); }
    let volumes: Vec<Volume> = leaves.iter().map(|&node| (*node).volume).collect();
    let volume = volumes[1..].iter().fold(volumes[0], |acc, &next| acc.merge(next));
    let origin = volume.center();
    let partition = if let Some(axis) = best_split_axis(&volumes, origin) {
        let axes = [Vector3::new(1.0,0.0,0.0), Vector3::new(0.0,1.0,0.0), Vector3::new(0.0,0.0,1.0)];
        let is_left = |node: *mut TreeNode| axes[axis].dot((*node).volume.center() - origin) <= 0.0;
        let (mut begin, mut end) = (0, count);
        loop {
            while begin != end && is_left(leaves[begin]) { begin += 1; }
            if begin == end { break; }
            while begin != end && !is_left(leaves[end-1]) { end -= 1; }
            if begin == end { break; }
            end -= 1; leaves.swap(begin, end); begin += 1;
        }
        // Non-finite boxes can defeat the two comparisons; split safely.
        if begin == 0 || begin == count { count/2 + 1 } else { begin }
    } else { count/2 + 1 };
    // Allocate before recursion, matching the original allocation order.
    let node = alloc(ctx, std::ptr::null_mut(), &volume.min, &volume.max);
    let (a,b) = leaves.split_at_mut(partition);
    let left = top_down(ctx, a, threshold, alloc);
    let right = top_down(ctx, b, threshold, alloc);
    (*node).children = [left,right];
    (*left).parent = node; (*right).parent = node;
    node
}

/// # Safety
/// leaves points to count writable, valid leaf pointers; callbacks must not
/// re-enter the tree. count must be positive and threshold must exceed one.
#[no_mangle]
pub unsafe extern "C" fn godot_dynamic_bvh_rebuild(ctx: *mut c_void, leaves: *mut *mut TreeNode, count: usize, threshold: usize,
    alloc: AllocateNode) -> *mut TreeNode {
    if leaves.is_null() || count == 0 || threshold == 1 { return std::ptr::null_mut(); }
    let leaves = std::slice::from_raw_parts_mut(leaves, count);
    let root = if threshold == 0 { bottom_up(ctx, leaves, alloc) } else { top_down(ctx, leaves, threshold, alloc) };
    (*root).parent = std::ptr::null_mut();
    root
}

/// # Safety
/// node must be a live internal node and root must be the tree's writable root.
#[no_mangle]
pub unsafe extern "C" fn godot_dynamic_bvh_rotate(node: *mut TreeNode, root: *mut *mut TreeNode) -> *mut TreeNode {
    let parent = (*node).parent;
    // Preserve the allocator-address-based ordering of the original DBVT.
    if parent.is_null() || (parent as usize) <= (node as usize) { return node; }
    let i = child_index(node); let j = 1-i;
    let sibling = (*parent).children[j];
    let grand = (*parent).parent;
    if grand.is_null() { *root = node; }
    else { let slot = child_index(parent); (*grand).children[slot] = node; }
    (*sibling).parent = node;
    (*parent).parent = node;
    (*node).parent = grand;
    let children = (*node).children;
    (*parent).children = children;
    (*children[0]).parent = parent;
    (*children[1]).parent = parent;
    (*node).children[i] = parent;
    (*node).children[j] = sibling;
    std::ptr::swap(std::ptr::addr_of_mut!((*parent).volume), std::ptr::addr_of_mut!((*node).volume));
    parent
}

#[cfg(test)]
mod tree_tests {
    use super::*;
    unsafe extern "C" fn alloc(_: *mut c_void, parent: *mut TreeNode, min: *const Vector3, max: *const Vector3) -> *mut TreeNode {
        Box::into_raw(Box::new(TreeNode { volume: Volume { min:*min, max:*max }, parent, children:[std::ptr::null_mut();2] }))
    }
    unsafe extern "C" fn free(_: *mut c_void, node: *mut TreeNode) { drop(Box::from_raw(node)); }
    unsafe fn new_leaf(x: Real) -> *mut TreeNode {
        let min=Vector3::new(x,0.0,0.0); let max=Vector3::new(x+1.0,1.0,1.0);
        alloc(std::ptr::null_mut(),std::ptr::null_mut(),&min,&max)
    }
    unsafe fn validate(node: *mut TreeNode, parent: *mut TreeNode) -> usize {
        assert_eq!((*node).parent,parent);
        if leaf(node) {return 1;}
        let [a,b]=(*node).children;
        assert!((*node).volume.contains((*a).volume)); assert!((*node).volume.contains((*b).volume));
        validate(a,node)+validate(b,node)
    }
    unsafe fn destroy(node: *mut TreeNode) { if !leaf(node) {let [a,b]=(*node).children;destroy(a);destroy(b);} free(std::ptr::null_mut(),node); }
    #[test]
    fn insertion_removal_and_reinsert_keep_ids() { unsafe {
        let ctx=std::ptr::null_mut();let mut root=std::ptr::null_mut();let mut tie=134775813;
        let a=new_leaf(0.0);let b=new_leaf(4.0);let c=new_leaf(2.0);
        for node in [a,b,c] {root=godot_dynamic_bvh_insert(ctx,root,root,node,&mut tie,alloc);}
        assert_eq!(validate(root,std::ptr::null_mut()),3);
        godot_dynamic_bvh_remove(ctx,&mut root,b,free);
        assert_eq!(validate(root,std::ptr::null_mut()),2);
        root=godot_dynamic_bvh_insert(ctx,root,root,b,&mut tie,alloc);
        assert_eq!(validate(root,std::ptr::null_mut()),3);destroy(root);
    }}
    #[test]
    fn bottom_and_top_down_rebuild() { unsafe {
        for threshold in [0,2,128] {
            let mut nodes:Vec<_>=(0..9).map(|i|new_leaf(i as Real)).collect();
            let root=godot_dynamic_bvh_rebuild(std::ptr::null_mut(),nodes.as_mut_ptr(),nodes.len(),threshold,alloc);
            assert_eq!(validate(root,std::ptr::null_mut()),9);destroy(root);
        }
    }}
    #[test]
    fn rotate_preserves_leaf_links_and_bounds() { unsafe {
        // Arrange adjacent nodes so that the parent address is greater than
        // the internal child's address, exercising the original rotation rule.
        let a = new_leaf(0.0);
        let b = new_leaf(2.0);
        let c = new_leaf(4.0);
        let ab = (*a).volume.merge((*b).volume);
        let all = ab.merge((*c).volume);
        let mut nodes = [
            TreeNode { volume: ab, parent: std::ptr::null_mut(), children: [a,b] },
            TreeNode { volume: all, parent: std::ptr::null_mut(), children: [std::ptr::null_mut(),c] },
        ];
        let child = nodes.as_mut_ptr();
        let parent = child.add(1);
        (*child).parent = parent;
        (*parent).children[0] = child;
        (*a).parent = child;
        (*b).parent = child;
        (*c).parent = parent;
        let mut root = parent;
        assert_eq!(godot_dynamic_bvh_rotate(child, &mut root), parent);
        assert_eq!(root, child);
        assert_eq!((*child).volume, all);
        assert_eq!((*parent).volume, ab);
        assert_eq!(validate(root, std::ptr::null_mut()), 3);
        for leaf in [a,b,c] { free(std::ptr::null_mut(), leaf); }
    }}

}
