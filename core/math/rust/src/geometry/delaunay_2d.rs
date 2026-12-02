//**************************************************************************
//  delaunay_2d.rs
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

//! Bowyer-Watson triangulation ported from Delaunay2D (preserves insertion order).
use crate::math_defs::Real;
use crate::rect2::Rect2;
use crate::vector2::Vector2;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Triangle {
    pub points: [i32; 3],
    pub circum_center: Vector2,
    pub circum_radius_squared: Real,
}

pub fn create_triangle(vertices: &[Vector2], ids: [i32; 3]) -> Triangle {
    let origin = vertices[ids[0] as usize];
    let a = vertices[ids[1] as usize] - origin;
    let b = vertices[ids[2] as usize] - origin;
    let v = b * a.length_squared() - a * b.length_squared();
    let o = Vector2::new(v.y, -v.x) / (a.cross(b) * 2.0);
    Triangle { points: ids, circum_center: o + origin, circum_radius_squared: o.length_squared() }
}

pub fn triangulate(input: &[Vector2]) -> Vec<Triangle> {
    if input.len() <= 2 || input.len() > (i32::MAX - 3) as usize { return Vec::new(); }
    let count = input.len() as i32;
    let mut points = input.to_vec();
    let mut rect = Rect2::new(input[0], Vector2::default());
    for &p in &input[1..] { rect.expand_to(p); }
    let delta = if rect.size.x > rect.size.y { rect.size.x } else { rect.size.y };
    let c = rect.get_center();
    points.extend([
        Vector2::new(c.x - delta * 16.0, c.y - delta),
        Vector2::new(c.x, c.y + delta * 16.0),
        Vector2::new(c.x + delta * 16.0, c.y - delta),
    ]);
    let mut triangles = vec![create_triangle(&points, [count, count + 1, count + 2])];
    for i in 0..count {
        let mut polygon: Vec<([i32; 2], bool)> = Vec::new();
        for j in (0..triangles.len()).rev() {
            let t = triangles[j];
            if points[i as usize].distance_squared_to(t.circum_center) < t.circum_radius_squared {
                for k in 0..3 {
                    let a = t.points[k];
                    let b = t.points[(k + 1) % 3];
                    polygon.push(([a.min(b), a.max(b)], false));
                }
                triangles.remove(j);
            }
        }
        for j in 0..polygon.len() {
            if polygon[j].1 { continue; }
            for k in j + 1..polygon.len() {
                if polygon[k].0 == polygon[j].0 {
                    polygon[j].1 = true;
                    polygon[k].1 = true;
                    break;
                }
            }
            if !polygon[j].1 {
                triangles.push(create_triangle(&points, [polygon[j].0[0], polygon[j].0[1], i]));
            }
        }
    }
    triangles.retain(|t| t.points.iter().all(|&i| i < count));
    triangles
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn triangle_circle_and_square() {
        let p = [Vector2::new(0.0, 0.0), Vector2::new(1.0, 0.0), Vector2::new(0.0, 1.0), Vector2::new(1.0, 1.0)];
        let t = create_triangle(&p, [0, 1, 2]);
        assert_eq!(t.circum_center, Vector2::new(0.5, 0.5));
        assert_eq!(t.circum_radius_squared, 0.5);
        assert_eq!(triangulate(&p[..3]).len(), 1);
        assert_eq!(triangulate(&p).len(), 2);
        assert!(triangulate(&p[..2]).is_empty());
    }
    #[test]
    fn collinear() {
        let p = [Vector2::new(0.0, 0.0), Vector2::new(1.0, 0.0), Vector2::new(2.0, 0.0)];
        assert!(triangulate(&p).is_empty());
    }
}

#[path = "../ffi/delaunay_2d.rs"]
pub mod ffi;
