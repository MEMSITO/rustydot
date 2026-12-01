//**************************************************************************
//  bvh.rs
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

//! C ABI adapters for the default 3D BVH specialization.

use super::*;

/// # Safety
/// Bounds and group A contain count initialized items. Both group buffers
/// have capacity for count items, do not overlap, and count_a/count_b are valid.
#[no_mangle]
pub unsafe extern "C" fn godot_bvh_partition(bounds: *const Abb, count: usize, center: *const Vector3,
    order: *const i32, max_items: usize, group_a: *mut u16, group_b: *mut u16,
    count_a: *mut i32, count_b: *mut i32) -> bool {
    if count < 2 || count > i32::MAX as usize || count > isize::MAX as usize / std::mem::size_of::<Abb>()
        || bounds.is_null() || center.is_null() || order.is_null() || group_a.is_null() || group_b.is_null()
        || count_a.is_null() || count_b.is_null() { return false; }
    let bounds = std::slice::from_raw_parts(bounds, count);
    let input = std::slice::from_raw_parts(group_a, count);
    let order = [*order as usize, *order.add(1) as usize, *order.add(2) as usize];
    let Some((a, b)) = partition(bounds, input, *center, order, max_items) else { return false; };
    std::ptr::copy_nonoverlapping(a.as_ptr(), group_a, a.len());
    std::ptr::copy_nonoverlapping(b.as_ptr(), group_b, b.len());
    *count_a = a.len() as i32;
    *count_b = b.len() as i32;
    true
}

/// # Safety
/// Both box pointers and the plane array are readable. Output has capacity
/// for plane_count indices. No buffers may overlap the output.
#[no_mangle]
pub unsafe extern "C" fn godot_bvh_cutting_planes(min: *const Vector3, neg_max: *const Vector3,
    planes: *const Plane, plane_count: usize, out: *mut u32) -> u32 {
    if plane_count == 0 { return 0; }
    if min.is_null() || neg_max.is_null() || planes.is_null() || out.is_null()
        || plane_count > u32::MAX as usize || plane_count > isize::MAX as usize / std::mem::size_of::<Plane>() { return 0; }
    let abb = Abb { min: *min, neg_max: *neg_max };
    let planes = std::slice::from_raw_parts(planes, plane_count);
    let mut count = 0;
    for i in abb.cutting_planes(planes) {
        *out.add(count) = i;
        count += 1;
    }
    count as u32
}

/// # Safety
/// All inputs must be readable for their given lengths. Empty arrays may be null.
#[no_mangle]
pub unsafe extern "C" fn godot_bvh_selected_planes(min: *const Vector3, neg_max: *const Vector3,
    planes: *const Plane, plane_count: usize, ids: *const u32, id_count: usize) -> bool {
    if id_count == 0 { return true; }
    if min.is_null() || neg_max.is_null() || planes.is_null() || ids.is_null()
        || plane_count > isize::MAX as usize / std::mem::size_of::<Plane>()
        || id_count > isize::MAX as usize / std::mem::size_of::<u32>() { return false; }
    let abb = Abb { min: *min, neg_max: *neg_max };
    abb.intersects_selected_planes(std::slice::from_raw_parts(planes, plane_count), std::slice::from_raw_parts(ids, id_count))
}
