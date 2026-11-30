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

use crate::aabb::{Real, CMP_EPSILON, is_equal_approx_real};
use crate::vector2::Vector2;

#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_get_closest_point_to_segment(p_point: *const Vector2, p_segment_a: *const Vector2, p_segment_b: *const Vector2, out: *mut Vector2) {
    let a = *p_segment_a; let b = *p_segment_b;
    let p = *p_point - a; let n = b - a; let l2 = n.length_squared();
    let result = if l2 < 1e-20_f32 as Real { a } else {
        let d = n.dot(p) / l2;
        if d <= 0.0 { a } else if d >= 1.0 { b } else { a + n * d }
    }; out.write(result);
}

#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_get_closest_point_to_segment_uncapped(p_point: *const Vector2, p_segment_a: *const Vector2, p_segment_b: *const Vector2, out: *mut Vector2) {
    let a = *p_segment_a; let b = *p_segment_b;
    let p = *p_point - a; let n = b - a; let l2 = n.length_squared();
    let result = if l2 < 1e-20_f32 as Real { a } else {
        let d = n.dot(p) / l2;
        a + n * d
    }; out.write(result);
}

#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_is_point_in_triangle(p_point: *const Vector2, p_a: *const Vector2, p_b: *const Vector2, p_c: *const Vector2) -> bool {
    let a = *p_a - *p_point; let b = *p_b - *p_point; let c = *p_c - *p_point;
    let orientation = a.cross(b) > 0.0;
    (b.cross(c) > 0.0) == orientation && (c.cross(a) > 0.0) == orientation
}

#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_line_intersects_line(p_from_a: *const Vector2, p_dir_a: *const Vector2, p_from_b: *const Vector2, p_dir_b: *const Vector2, r_result: *mut Vector2) -> bool {
    let a = *p_dir_a; let b = *p_dir_b;
    let denom = b.y * a.x - b.x * a.y;
    if denom.abs() < CMP_EPSILON { return false; }
    let v = *p_from_a - *p_from_b;
    let t = (b.x * v.y - b.y * v.x) / denom;
    r_result.write(*p_from_a + a * t); true
}

#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_segment_intersects_segment(p_from_a: *const Vector2, p_to_a: *const Vector2, p_from_b: *const Vector2, p_to_b: *const Vector2, r_result: *mut Vector2) -> bool {
    match segment_intersects_segment(*p_from_a,*p_to_a,*p_from_b,*p_to_b) {
        Some(p) => { if !r_result.is_null() { r_result.write(p); } true }, None => false
    }
}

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
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_segment_intersects_circle(p_from: *const Vector2, p_to: *const Vector2, p_circle_pos: *const Vector2, p_circle_radius: Real) -> Real {
    let line = *p_to - *p_from; let offset = *p_from - *p_circle_pos;
    let a = line.dot(line); let b = 2.0 * offset.dot(line);
    let c = offset.dot(offset) - p_circle_radius*p_circle_radius;
    let disc = b*b-4.0*a*c; if disc < 0.0 { return -1.0; }
    let root = disc.sqrt(); let r1 = (-b-root)/(2.0*a); let r2 = (-b+root)/(2.0*a);
    if r1 >= 0.0 && r1 <= 1.0 { r1 } else if r2 >= 0.0 && r2 <= 1.0 { r2 } else { -1.0 }
}

#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_get_closest_points_between_segments(p_p1: *const Vector2, p_q1: *const Vector2, p_p2: *const Vector2, p_q2: *const Vector2, p_c1: *mut Vector2, p_c2: *mut Vector2) -> Real {
    let p1=*p_p1; let p2=*p_p2; let d1=*p_q1-p1; let d2=*p_q2-p2; let r=p1-p2;
    let a=d1.dot(d1); let e=d2.dot(d2); let f=d2.dot(r);
    let (mut s,mut t);
    if a <= CMP_EPSILON && e <= CMP_EPSILON { p_c1.write(p1); p_c2.write(p2); return (p1-p2).length(); }
    if a <= CMP_EPSILON { s=0.0; t=(f/e).clamp(0.0,1.0); } else {
        let c=d1.dot(r);
        if e <= CMP_EPSILON { t=0.0; s=(-c/a).clamp(0.0,1.0); } else {
            let b=d1.dot(d2); let denom=a*e-b*b;
            s=if denom!=0.0 { ((b*f-c*e)/denom).clamp(0.0,1.0) } else { 0.0 };
            t=(b*s+f)/e;
            if t<0.0 { t=0.0; s=(-c/a).clamp(0.0,1.0); } else if t>1.0 { t=1.0; s=((b-c)/a).clamp(0.0,1.0); }
        }
    }
    let c1=p1+d1*s; let c2=p2+d2*t; p_c1.write(c1); p_c2.write(c2); (c1-c2).length()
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
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_is_polygon_clockwise(points:*const Vector2,len:usize)->bool {
    if len<3 {return false;} is_polygon_clockwise(std::slice::from_raw_parts(points,len))
}
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_is_point_in_polygon(point:*const Vector2,points:*const Vector2,len:usize)->bool {
    if len<3 {return false;} is_point_in_polygon(*point,std::slice::from_raw_parts(points,len))
}
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_is_segment_intersecting_polygon(from:*const Vector2,to:*const Vector2,points:*const Vector2,len:usize)->bool {
    if len==0 {return false;} let p=std::slice::from_raw_parts(points,len);
    (0..len).any(|i|segment_intersects_segment(*from,*to,p[i],p[(i+1)%len]).is_some())
}
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_bresenham_line(from:*const Vector2i,to:*const Vector2i,out:*mut Vector2i,len:usize) {
    let a=*from;let b=*to;let dx=b.x as i64-a.x as i64;let dy=b.y as i64-a.y as i64;
    let sx=dx.signum();let sy=dy.signum();let (dx,dy)=(dx.abs()*2,dy.abs()*2);
    let mut x=a.x as i64;let mut y=a.y as i64;let mut err=dx.max(dy)/2;
    for i in 0..len {out.add(i).write(Vector2i::new(x as i32,y as i32));if x==b.x as i64 && y==b.y as i64 {break;}
        if dx>dy {x+=sx;err-=dy;if err<0 {y+=sy;err+=dx;}} else {y+=sy;err-=dx;if err<0{x+=sx;err+=dy;}}
    }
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
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_convex_hull(points:*const Vector2,len:usize,out:*mut Vector2,capacity:usize)->usize {
    if len==0{return 0;}let h=convex_hull_sorted(std::slice::from_raw_parts(points,len));if h.len()>capacity{return 0;}
    std::ptr::copy_nonoverlapping(h.as_ptr(),out,h.len());h.len()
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
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_make_atlas(sizes:*const Vector2i,len:usize,positions:*mut Vector2i,size:*mut Vector2i)->bool {
    if len==0{return false;}let sizes=std::slice::from_raw_parts(sizes,len);
    if let Some((p,s))=make_atlas_sorted(sizes){std::ptr::copy_nonoverlapping(p.as_ptr(),positions,p.len());size.write(s);true}else{false}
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
