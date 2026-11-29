//**************************************************************************
//  vector3i.rs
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

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Vector3i {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

const _: () = assert!(std::mem::size_of::<Vector3i>() == 3 * std::mem::size_of::<i32>());

impl Vector3i {
    #[inline]
    pub const fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } }

    // Returns the Vector3i::Axis value: 0 = X, 1 = Y, 2 = Z.
    #[inline]
    pub fn min_axis_index(self) -> i32 {
        if self.x < self.y {
            if self.x < self.z { 0 } else { 2 }
        } else if self.y < self.z {
            1
        } else {
            2
        }
    }

    #[inline]
    pub fn max_axis_index(self) -> i32 {
        if self.x < self.y {
            if self.y < self.z { 2 } else { 1 }
        } else if self.x < self.z {
            2
        } else {
            0
        }
    }

    #[inline]
    pub fn clamp(self, min: Self, max: Self) -> Self {
        Self::new(
            clamp(self.x, min.x, max.x),
            clamp(self.y, min.y, max.y),
            clamp(self.z, min.z, max.z),
        )
    }

    #[inline]
    pub fn clampi(self, min: i32, max: i32) -> Self {
        Self::new(clamp(self.x, min, max), clamp(self.y, min, max), clamp(self.z, min, max))
    }

    #[inline]
    pub fn snapped(self, step: Self) -> Self {
        Self::new(snapped(self.x, step.x), snapped(self.y, step.y), snapped(self.z, step.z))
    }

    #[inline]
    pub fn snappedi(self, step: i32) -> Self {
        Self::new(snapped(self.x, step), snapped(self.y, step), snapped(self.z, step))
    }
}

// Same semantics as the CLAMP macro: no panic when lo > hi.
#[inline]
fn clamp(v: i32, lo: i32, hi: i32) -> i32 { if v < lo { lo } else if v > hi { hi } else { v } }

// Same semantics as Math::snapped(double, double) with int arguments:
// the computation is done in f64, the result is converted back to i32.
#[inline]
fn snapped(v: i32, step: i32) -> i32 {
    if step == 0 {
        return v;
    }
    (((v as f64) / (step as f64) + 0.5).floor() * (step as f64)) as i32
}

// C ABI: pointers for all Vector3i arguments/results, as in vector2.rs.
#[no_mangle] pub unsafe extern "C" fn godot_vector3i_min_axis_index(v: *const Vector3i) -> i32 { (*v).min_axis_index() }
#[no_mangle] pub unsafe extern "C" fn godot_vector3i_max_axis_index(v: *const Vector3i) -> i32 { (*v).max_axis_index() }
#[no_mangle] pub unsafe extern "C" fn godot_vector3i_clamp(v: *const Vector3i, min: *const Vector3i, max: *const Vector3i, out: *mut Vector3i) { *out = (*v).clamp(*min, *max); }
#[no_mangle] pub unsafe extern "C" fn godot_vector3i_clampi(v: *const Vector3i, min: i32, max: i32, out: *mut Vector3i) { *out = (*v).clampi(min, max); }
#[no_mangle] pub unsafe extern "C" fn godot_vector3i_snapped(v: *const Vector3i, step: *const Vector3i, out: *mut Vector3i) { *out = (*v).snapped(*step); }
#[no_mangle] pub unsafe extern "C" fn godot_vector3i_snappedi(v: *const Vector3i, step: i32, out: *mut Vector3i) { *out = (*v).snappedi(step); }
