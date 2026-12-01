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

//! C ABI adapter for the geometry_2d module.

use super::*;

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_get_closest_point_to_segment(p_point: *const Vector2, p_segment_a: *const Vector2, p_segment_b: *const Vector2, out: *mut Vector2) { out.write(get_closest_point_to_segment(*p_point,*p_segment_a,*p_segment_b)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_get_closest_point_to_segment_uncapped(p_point: *const Vector2, p_segment_a: *const Vector2, p_segment_b: *const Vector2, out: *mut Vector2) { out.write(get_closest_point_to_segment_uncapped(*p_point,*p_segment_a,*p_segment_b)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_is_point_in_triangle(p_point: *const Vector2, p_a: *const Vector2, p_b: *const Vector2, p_c: *const Vector2) -> bool {
    let a = *p_a - *p_point; let b = *p_b - *p_point; let c = *p_c - *p_point;
    let orientation = a.cross(b) > 0.0;
    (b.cross(c) > 0.0) == orientation && (c.cross(a) > 0.0) == orientation
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_line_intersects_line(p_from_a: *const Vector2, p_dir_a: *const Vector2, p_from_b: *const Vector2, p_dir_b: *const Vector2, r_result: *mut Vector2) -> bool {
    let a = *p_dir_a; let b = *p_dir_b;
    let denom = b.y * a.x - b.x * a.y;
    if denom.abs() < CMP_EPSILON { return false; }
    let v = *p_from_a - *p_from_b;
    let t = (b.x * v.y - b.y * v.x) / denom;
    r_result.write(*p_from_a + a * t); true
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_segment_intersects_segment(p_from_a: *const Vector2, p_to_a: *const Vector2, p_from_b: *const Vector2, p_to_b: *const Vector2, r_result: *mut Vector2) -> bool {
    match segment_intersects_segment(*p_from_a,*p_to_a,*p_from_b,*p_to_b) {
        Some(p) => { if !r_result.is_null() { r_result.write(p); } true }, None => false
    }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_segment_intersects_circle(p_from: *const Vector2, p_to: *const Vector2, p_circle_pos: *const Vector2, p_circle_radius: Real) -> Real {
    let line = *p_to - *p_from; let offset = *p_from - *p_circle_pos;
    let a = line.dot(line); let b = 2.0 * offset.dot(line);
    let c = offset.dot(offset) - p_circle_radius*p_circle_radius;
    let disc = b*b-4.0*a*c; if disc < 0.0 { return -1.0; }
    let root = disc.sqrt(); let r1 = (-b-root)/(2.0*a); let r2 = (-b+root)/(2.0*a);
    if r1 >= 0.0 && r1 <= 1.0 { r1 } else if r2 >= 0.0 && r2 <= 1.0 { r2 } else { -1.0 }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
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

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_is_polygon_clockwise(points:*const Vector2,len:usize)->bool {
    if len<3 {return false;} is_polygon_clockwise(std::slice::from_raw_parts(points,len))
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_is_point_in_polygon(point:*const Vector2,points:*const Vector2,len:usize)->bool {
    if len<3 {return false;} is_point_in_polygon(*point,std::slice::from_raw_parts(points,len))
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_is_segment_intersecting_polygon(from:*const Vector2,to:*const Vector2,points:*const Vector2,len:usize)->bool {
    if len==0 {return false;} let p=std::slice::from_raw_parts(points,len);
    (0..len).any(|i|segment_intersects_segment(*from,*to,p[i],p[(i+1)%len]).is_some())
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_bresenham_line(from:*const Vector2i,to:*const Vector2i,out:*mut Vector2i,len:usize) {
    let a=*from;let b=*to;let dx=b.x as i64-a.x as i64;let dy=b.y as i64-a.y as i64;
    let sx=dx.signum();let sy=dy.signum();let (dx,dy)=(dx.abs()*2,dy.abs()*2);
    let mut x=a.x as i64;let mut y=a.y as i64;let mut err=dx.max(dy)/2;
    for i in 0..len {out.add(i).write(Vector2i::new(x as i32,y as i32));if x==b.x as i64 && y==b.y as i64 {break;}
        if dx>dy {x+=sx;err-=dy;if err<0 {y+=sy;err+=dx;}} else {y+=sy;err-=dx;if err<0{x+=sx;err+=dy;}}
    }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_convex_hull(points:*const Vector2,len:usize,out:*mut Vector2,capacity:usize)->usize {
    if len==0{return 0;}let h=convex_hull_sorted(std::slice::from_raw_parts(points,len));if h.len()>capacity{return 0;}
    std::ptr::copy_nonoverlapping(h.as_ptr(),out,h.len());h.len()
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_make_atlas(sizes:*const Vector2i,len:usize,positions:*mut Vector2i,size:*mut Vector2i)->bool {
    if len==0{return false;}let sizes=std::slice::from_raw_parts(sizes,len);
    if let Some((p,s))=make_atlas_sorted(sizes){std::ptr::copy_nonoverlapping(p.as_ptr(),positions,p.len());size.write(s);true}else{false}
}

/// # Safety
/// All inputs must be readable, properly aligned values for this call.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_2d_segment_intersects_rect(from: *const Vector2, to: *const Vector2, rect: *const crate::rect2::Rect2) -> bool {
    segment_intersects_rect(*from, *to, *rect)
}
