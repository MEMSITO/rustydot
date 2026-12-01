//**************************************************************************
//  math_defs.rs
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

//! Numeric definitions shared by the Rust math crate.
//! Real matches the engine's real_t; Color remains f32 regardless of precision.

#[cfg(not(feature = "double_precision"))]
pub type Real = f32;
#[cfg(feature = "double_precision")]
pub type Real = f64;

pub const CMP_EPSILON: Real = 0.00001;
/// Default Godot tolerance; C++ can explicitly supply its precise-check tolerance.
pub const UNIT_EPSILON: Real = 0.001;
pub const PRECISE_UNIT_EPSILON: Real = 0.00001;

#[inline]
pub fn is_equal_approx_real(a: Real, b: Real) -> bool {
    if a == b {
        return true;
    }
    let mut tolerance = CMP_EPSILON * a.abs();
    if tolerance < CMP_EPSILON {
        tolerance = CMP_EPSILON;
    }
    (a - b).abs() < tolerance
}

/// The C++ constant is also used directly by double-valued algorithms.
pub const CMP_EPSILON_F64: f64 = 0.00001;
pub const PI: Real = core::f64::consts::PI as Real;
pub const TAU: Real = core::f64::consts::TAU as Real;
pub const SQRT2: Real = core::f64::consts::SQRT_2 as Real;
pub const CMP_EPSILON2: Real = (CMP_EPSILON_F64 * CMP_EPSILON_F64) as Real;
pub const CMP_NORMALIZE_TOLERANCE: Real = 0.000001;
pub const CMP_POINT_IN_PLANE_EPSILON: Real = 0.00001;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn comparison_contract() {
        assert!(is_equal_approx_real(Real::INFINITY, Real::INFINITY));
        assert!(!is_equal_approx_real(Real::NAN, Real::NAN));
        assert!(is_equal_approx_real(0.0, CMP_EPSILON / 2.0));
        assert!(!is_equal_approx_real(0.0, CMP_EPSILON * 2.0));
    }
}
