//**************************************************************************
//  geometry_2d.rs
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

use crate::math_defs::{Real, CMP_EPSILON, is_equal_approx_real};
use crate::vector2::Vector2;


pub fn segment_intersects_segment(a: Vector2, end: Vector2, c: Vector2, d: Vector2) -> Option<Vector2> {
    let b = end - a; let c = c - a; let d = d - a;
    let len = b.dot(b); if len <= 0.0 { return None; }
    let bn = b / len;
    let c = Vector2::new(c.x*bn.x+c.y*bn.y,c.y*bn.x-c.x*bn.y);
    let d = Vector2::new(d.x*bn.x+d.y*bn.y,d.y*bn.x-d.x*bn.y);
    if (c.y < -CMP_EPSILON && d.y < -CMP_EPSILON) || (c.y > CMP_EPSILON && d.y > CMP_EPSILON) || is_equal_approx_real(c.y,d.y) { return None; }
    let pos = d.x + (c.x-d.x)*d.y/(d.y-c.y);
    if pos < 0.0 || pos > 1.0 { return None; }
    Some(a+b*pos)
}


use crate::vector2i::Vector2i;

pub fn is_polygon_clockwise(points: &[Vector2]) -> bool {
    if points.len()<3 {return false;}
    let mut sum=0.0;
    for i in 0..points.len() {let a=points[i];let b=points[(i+1)%points.len()];sum+=(b.x-a.x)*(b.y+a.y);} sum>0.0
}
pub fn is_point_in_polygon(point: Vector2, points: &[Vector2]) -> bool {
    if points.len()<3 {return false;}
    let mut far=Vector2::new(-1e20,-1e20); let mut opposite=Vector2::new(1e20,1e20);
    for p in points {far=Vector2::new(if far.x>p.x {far.x}else{p.x},if far.y>p.y{far.y}else{p.y});
        opposite=Vector2::new(if opposite.x<p.x{opposite.x}else{p.x},if opposite.y<p.y{opposite.y}else{p.y});}
    let d=far-opposite;far=far+Vector2::new(d.x*1.221313,d.y*1.512312);
    let mut odd=false;
    for i in 0..points.len() {if let Some(hit)=segment_intersects_segment(points[i],points[(i+1)%points.len()],point,far) {odd=!odd;if hit.is_equal_approx(point){return true;}}} odd
}


/// Monotone chain; input must be sorted lexicographically by Godot.
pub fn convex_hull_sorted(points:&[Vector2])->Vec<Vector2> {
    let n=points.len();if n==0{return Vec::new();}
    let mut h:Vec<Vector2>=Vec::with_capacity(n.saturating_mul(2));
    for &p in points {while h.len()>=2 && (h[h.len()-1]-h[h.len()-2]).cross(p-h[h.len()-2])<=0.0 {h.pop();}h.push(p);}
    let t=h.len()+1;
    for i in (0..n-1).rev() {let p=points[i];while h.len()>=t && (h[h.len()-1]-h[h.len()-2]).cross(p-h[h.len()-2])<=0.0 {h.pop();}h.push(p);}
    h
}


/// Scanline stacking. Sizes must be sorted by descending width, as in Geometry2D.
pub fn make_atlas_sorted(sizes:&[Vector2i])->Option<(Vec<Vector2i>,Vector2i)> {
    if sizes.is_empty() || sizes.iter().any(|p|p.x<=0 || p.y<=0 || p.x>4096) {return None;}
    let widest=sizes.iter().map(|p|p.x).max()?;
    let mut best:Option<(Vec<Vector2i>,Vector2i)>=None;
    let mut best_aspect:Real=1e20;
    for i in 0..=12 {
        let w=1_i32<<i;if w<widest{continue;}
        let mut hmax=vec![0_i32;w as usize];let mut positions=Vec::with_capacity(sizes.len());
        let(mut ofs,mut limit_h,mut max_h,mut max_w)=(0_i32,0_i32,0_i32,0_i32);
        for s in sizes {
            if ofs+s.x>w{ofs=0;}
            let from_y=*hmax[ofs as usize..(ofs+s.x) as usize].iter().max()?;
            positions.push(Vector2i::new(ofs,from_y));
            let end_h=from_y.checked_add(s.y)?;let end_w=ofs+s.x;
            if ofs==0{limit_h=end_h;}
            hmax[ofs as usize..end_w as usize].fill(end_h);
            max_h=max_h.max(end_h);max_w=max_w.max(end_w);
            if ofs==0 || end_h>limit_h{ofs+=s.x;}
        }
        let h=(max_h as u32).checked_next_power_of_two()? as Real;
        let w=(max_w as u32).checked_next_power_of_two()? as Real;
        let aspect=if h>w {h/w}else{w/h};
        if aspect<best_aspect{best_aspect=aspect;best=Some((positions,Vector2i::new(max_w,max_h)));}
    }
    best
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crossing_segments_and_parallel() {
        let a=Vector2::new(0.0,0.0);let b=Vector2::new(2.0,2.0);
        assert_eq!(segment_intersects_segment(a,b,Vector2::new(0.0,2.0),Vector2::new(2.0,0.0)),Some(Vector2::new(1.0,1.0)));
        assert_eq!(segment_intersects_segment(a,b,Vector2::new(0.0,1.0),Vector2::new(2.0,3.0)),None);
    }
    #[test]
    fn polygon_and_hull() {
        let p=[Vector2::new(0.0,0.0),Vector2::new(2.0,0.0),Vector2::new(2.0,2.0),Vector2::new(0.0,2.0)];
        assert!(!is_polygon_clockwise(&p));assert!(is_point_in_polygon(Vector2::new(1.0,1.0),&p));
        assert!(!is_point_in_polygon(Vector2::new(3.0,1.0),&p));
        let h=convex_hull_sorted(&[p[0],p[3],Vector2::new(1.0,1.0),p[1],p[2]]);
        assert_eq!(h.len(),5);assert_eq!(h.first(),h.last());
    }
    #[test]
    fn bresenham_and_atlas() {
        let a=Vector2i::new(0,0);let b=Vector2i::new(3,1);let mut out=[a;4];
        unsafe {godot_geometry_2d_bresenham_line(&a,&b,out.as_mut_ptr(),out.len());}
        assert_eq!(out,[a,Vector2i::new(1,0),Vector2i::new(2,1),b]);
        let (positions,size)=make_atlas_sorted(&[Vector2i::new(2,2),Vector2i::new(2,2)]).unwrap();
        assert_eq!(positions.len(),2);assert_ne!(positions[0],positions[1]);assert!(size.x>=2 && size.y>=2);
    }
}

pub fn get_closest_point_to_segment(point: Vector2, a: Vector2, b: Vector2) -> Vector2 {

    let p = point - a; let n = b - a; let l2 = n.length_squared();
    if l2 < 1e-20_f32 as Real { a } else {
        let d = n.dot(p) / l2;
        if d <= 0.0 { a } else if d >= 1.0 { b } else { a + n * d }
    }
}


pub fn get_closest_point_to_segment_uncapped(point: Vector2, a: Vector2, b: Vector2) -> Vector2 {

    let p = point - a; let n = b - a; let l2 = n.length_squared();
    if l2 < 1e-20_f32 as Real { a } else {
        let d = n.dot(p) / l2;
        a + n * d
    }
}


#[path = "../ffi/geometry_2d.rs"]
pub mod ffi;
pub use self::ffi::*;

pub fn segment_intersects_rect(from: Vector2, to: Vector2, rect: crate::rect2::Rect2) -> bool {
    if rect.has_point(from) || rect.has_point(to) { return true; }
    let corners = [rect.position, rect.position + Vector2::new(rect.size.x, 0.0),
        rect.position + rect.size, rect.position + Vector2::new(0.0, rect.size.y)];
    (0..4).any(|i| segment_intersects_segment(from, to, corners[i], corners[(i+1)%4]).is_some())
}

#[cfg(test)]
mod rectangle_tests {
    use super::*;
    #[test]
    fn crossing_and_outside() {
        let r = crate::rect2::Rect2::new(Vector2::new(0.0, 0.0), Vector2::new(2.0, 2.0));
        assert!(segment_intersects_rect(Vector2::new(-1.0, 1.0), Vector2::new(3.0, 1.0), r));
        assert!(!segment_intersects_rect(Vector2::new(-1.0, -1.0), Vector2::new(3.0, -1.0), r));
    }
}
