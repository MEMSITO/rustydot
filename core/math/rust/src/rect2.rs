//**************************************************************************
//  rect2.rs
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

use crate::aabb::{Real, CMP_EPSILON};
use crate::vector2::Vector2;
use crate::transform_2d::Transform2D;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect2 {
    pub position: Vector2,
    pub size: Vector2,
}
const _: () = assert!(std::mem::size_of::<Rect2>() == 4 * std::mem::size_of::<Real>());
const _: () = assert!(std::mem::align_of::<Rect2>() == std::mem::align_of::<Real>());
const _: () = assert!(std::mem::offset_of!(Rect2, position) == 0);
const _: () = assert!(std::mem::offset_of!(Rect2, size) == std::mem::size_of::<Vector2>());

// MIN/MAX match the C++ macros, including the operand chosen for ties and NaN.
#[inline] fn min(a: Real, b: Real) -> Real { if a < b { a } else { b } }
#[inline] fn max(a: Real, b: Real) -> Real { if a > b { a } else { b } }
#[inline] fn component(v: Vector2, axis: usize) -> Real { if axis == 0 { v.x } else { v.y } }
#[inline] fn set_component(v: &mut Vector2, axis: usize, value: Real) { if axis == 0 { v.x = value; } else { v.y = value; } }
#[inline] fn vmin(a: Vector2,b: Vector2) -> Vector2 { Vector2::new(min(a.x,b.x),min(a.y,b.y)) }
#[inline] fn vmax(a: Vector2,b: Vector2) -> Vector2 { Vector2::new(max(a.x,b.x),max(a.y,b.y)) }

impl Rect2 {
    pub const fn new(position: Vector2, size: Vector2) -> Self { Self { position, size } }
    pub fn end(self) -> Vector2 { self.position + self.size }
    #[inline] pub fn get_position(&self) -> Vector2 { self.position }
    #[inline] pub fn set_position(&mut self, position: Vector2) { self.position=position; }
    #[inline] pub fn get_size(&self) -> Vector2 { self.size }
    #[inline] pub fn set_size(&mut self, size: Vector2) { self.size=size; }
    #[inline] pub fn get_end(self) -> Vector2 { self.end() }
    #[inline] pub fn set_end(&mut self, end: Vector2) { self.size=end-self.position; }
    #[inline] pub fn expand(self, point: Vector2) -> Self { self.expanded(point) }
    #[inline] pub fn expand_to(&mut self, point: Vector2) { *self=self.expanded(point); }
    #[inline] pub fn grow_by(&mut self, amount: Real) { *self=self.grow(amount); }
    // Godot Side values: LEFT=0, TOP=1, RIGHT=2, BOTTOM=3.
    pub fn grow_side(self, side: u32, amount: Real) -> Self {
        let zero = 0.0;
        self.grow_individual(if side==0 {amount} else {zero},if side==1 {amount} else {zero},if side==2 {amount} else {zero},if side==3 {amount} else {zero})
    }
    pub fn get_area(self) -> Real { self.size.x * self.size.y }
    pub fn get_center(self) -> Vector2 { self.position + self.size * 0.5 }
    pub fn intersects(self, other: Self, borders: bool) -> bool {
        let a = self.end(); let b = other.end();
        if borders {
            !(self.position.x > b.x || a.x < other.position.x || self.position.y > b.y || a.y < other.position.y)
        } else {
            !(self.position.x >= b.x || a.x <= other.position.x || self.position.y >= b.y || a.y <= other.position.y)
        }
    }
    pub fn encloses(self, other: Self) -> bool {
        let a = self.end(); let b = other.end();
        other.position.x >= self.position.x && other.position.y >= self.position.y && b.x <= a.x && b.y <= a.y
    }
    pub fn intersection(self, other: Self) -> Self {
        if !self.intersects(other,false) { return Self::default(); }
        let p = vmax(other.position,self.position);
        Self::new(p, vmin(other.end(),self.end()) - p)
    }
    pub fn merge(self, other: Self) -> Self {
        let p = vmin(other.position,self.position);
        Self::new(p,vmax(other.end(),self.end()) - p)
    }
    pub fn has_point(self,p: Vector2) -> bool {
        let e = self.end();
        !(p.x < self.position.x || p.y < self.position.y || p.x >= e.x || p.y >= e.y)
    }
    pub fn grow_individual(self,left: Real,top: Real,right: Real,bottom: Real) -> Self {
        Self::new(Vector2::new(self.position.x-left,self.position.y-top),Vector2::new(self.size.x+(left+right),self.size.y+(top+bottom)))
    }
    pub fn expanded(self,p: Vector2) -> Self {
        let mut begin = self.position; let mut end = self.end();
        if p.x < begin.x { begin.x = p.x; } if p.y < begin.y { begin.y = p.y; }
        if p.x > end.x { end.x = p.x; } if p.y > end.y { end.y = p.y; }
        Self::new(begin,end-begin)
    }
    pub fn distance_to(self, point: Vector2) -> Real {
        let mut dist = 0.0; let mut inside = true; let end = self.end();
        if point.x < self.position.x { dist = self.position.x-point.x; inside = false; }
        if point.y < self.position.y { let d = self.position.y-point.y; dist = if inside {d} else {min(dist,d)}; inside = false; }
        if point.x >= end.x { let d = point.x-end.x; dist = if inside {d} else {min(dist,d)}; inside = false; }
        if point.y >= end.y { let d = point.y-end.y; dist = if inside {d} else {min(dist,d)}; inside = false; }
        if inside {0.0} else {dist}
    }
    pub fn has_area(self) -> bool { self.size.x > 0.0 && self.size.y > 0.0 }
    pub fn grow(self,amount: Real) -> Self { Self::new(self.position-Vector2::new(amount,amount),self.size+Vector2::new(amount*2.0,amount*2.0)) }
    pub fn abs(self) -> Self { Self::new(self.position+vmin(self.size,Vector2::default()),Vector2::new(self.size.x.abs(),self.size.y.abs())) }
    pub fn round(self) -> Self { Self::new(self.position.round(),self.size.round()) }
    pub fn get_support(self,dir: Vector2) -> Vector2 {
        let mut support=self.position; if dir.x>0.0 {support.x+=self.size.x;} if dir.y>0.0 {support.y+=self.size.y;} support
    }
    // Keep the original filled-polygon test (including an empty contour returning true).
    pub fn intersects_filled_polygon(self,points: &[Vector2]) -> bool {
        let center=self.get_center(); let end=self.end(); let mut plus=false; let mut minus=false;
        let Some(&last)=points.last() else {return true;}; let mut a=last;
        for &b in points {
            let mut r=b-a; let l=r.length();
            if l!=0.0 {
                let tg=Vector2::new(r.y,-r.x); let side=tg.dot(center)-tg.dot(a);
                if side<0.0 {plus=true;} else {minus=true;}
                r=r/l; let ir=Vector2::new(1.0/r.x,1.0/r.y);
                let u=self.position-a; let v=end-a;
                let t13=Vector2::new(u.x*ir.x,u.y*ir.y); let t24=Vector2::new(v.x*ir.x,v.y*ir.y);
                let tmin=max(min(t13.x,t24.x),min(t13.y,t24.y)); let tmax=min(max(t13.x,t24.x),max(t13.y,t24.y));
                if !(tmax<0.0 || tmin>tmax || tmin>=l) {return true;}
            }
            a=b;
        }
        !(plus && minus)
    }
    pub fn from_points(points: &[Vector2]) -> Self {
        let Some(&first) = points.first() else { return Self::default(); };
        let mut begin = first; let mut end = first;
        for p in &points[1..] {
            if p.x < begin.x { begin.x = p.x; } else if p.x > end.x { end.x = p.x; }
            if p.y < begin.y { begin.y = p.y; } else if p.y > end.y { end.y = p.y; }
        }
        Self::new(begin,end-begin)
    }
    pub fn intersects_segment(self,from: Vector2,to: Vector2) -> Option<(Vector2,Vector2)> {
        let mut lo: Real = 0.0; let mut hi: Real = 1.0; let mut axis = 0; let mut sign = 0.0;
        for i in 0..2 {
            let f = component(from,i); let t = component(to,i); let begin = component(self.position,i); let end = begin + component(self.size,i);
            let (cmin,cmax,csign) = if f < t {
                if f > end || t < begin { return None; }
                let length = t-f;
                (if f < begin {(begin-f)/length} else {0.0}, if t > end {(end-f)/length} else {1.0}, -1.0)
            } else {
                if t > end || f < begin { return None; }
                let length = t-f;
                (if f > end {(end-f)/length} else {0.0}, if t < begin {(begin-f)/length} else {1.0}, 1.0)
            };
            if cmin > lo { lo = cmin; axis = i; sign = csign; }
            if cmax < hi { hi = cmax; }
            if hi < lo { return None; }
        }
        let mut normal = Vector2::default(); set_component(&mut normal,axis,sign);
        Some((from+(to-from)*lo,normal))
    }
    pub fn intersects_ray(self,from: Vector2,dir: Vector2) -> Option<Vector2> {
        let mut dir = dir.normalized();
        if dir.x.abs() < CMP_EPSILON { dir.x = 1e-10; }
        if dir.y.abs() < CMP_EPSILON { dir.y = 1e-10; }
        let end = self.end();
        let x1 = (self.position.x-from.x)/dir.x; let x2 = (end.x-from.x)/dir.x;
        let y1 = (self.position.y-from.y)/dir.y; let y2 = (end.y-from.y)/dir.y;
        let lo = max(min(x1,x2),min(y1,y2)); let hi = min(max(x1,x2),max(y1,y2));
        if hi < 0.0 || lo > hi { None } else { Some(from+dir*if lo >= 0.0 {lo} else {hi}) }
    }
    // Original SAT axes and strict boundary tests are retained, including for skewed bases.
    pub fn intersects_transformed(self,t: Transform2D,other: Self) -> bool {
        let p = other.position; let e = other.end();
        let b = [t.xform(p),t.xform(Vector2::new(e.x,p.y)),t.xform(Vector2::new(p.x,e.y)),t.xform(e)];
        let p = self.position; let e = self.end();
        if !b.iter().any(|v| v.y > p.y) || !b.iter().any(|v| v.y < e.y) || !b.iter().any(|v| v.x > p.x) || !b.iter().any(|v| v.x < e.x) { return false; }
        let a = [p,Vector2::new(e.x,p.y),Vector2::new(p.x,e.y),e];
        for axis in &t.columns[..2] {
            let mut maxa = axis.dot(a[0]); let mut mina = maxa;
            let mut maxb = axis.dot(b[0]); let mut minb = maxb;
            for i in 1..4 { let dp = axis.dot(a[i]); maxa = max(dp,maxa); mina = min(dp,mina); }
            for i in 1..4 { let dp = axis.dot(b[i]); maxb = max(dp,maxb); minb = min(dp,minb); }
            if mina > maxb || minb > maxa { return false; }
        }
        true
    }
    pub fn intersection_transformed(self,t: Transform2D,other: Self) -> Self {
        let z = |v: Real| v.abs() < CMP_EPSILON;
        if (z(t.columns[0].y) && z(t.columns[1].x)) || (z(t.columns[0].x) && z(t.columns[1].y)) { return self.intersection(t.xform_rect(other)); }
        if !self.intersects_transformed(t,other) { return Self::default(); }
        let p = other.position; let e = other.end();
        let xf = [t.xform(p),t.xform(Vector2::new(e.x,p.y)),t.xform(e),t.xform(Vector2::new(p.x,e.y))];
        // Sutherland–Hodgman clipping, original order of four half-planes.
        let mut subject = [Vector2::default(); 8]; subject[..4].copy_from_slice(&xf); let mut count = 4;
        let begin = self.position; let end = self.end();
        for edge in 0..4 {
            let axis = edge % 2; let other_axis = 1-axis; let is_min = edge < 2;
            let limit = component(if is_min {begin} else {end},axis);
            let inside = |p: Vector2| if is_min {component(p,axis) >= limit} else {component(p,axis) <= limit};
            let mut output = [Vector2::default(); 8]; let mut n = 0;
            let mut prev = subject[count-1]; let mut prev_in = inside(prev);
            for &curr in &subject[..count] {
                let curr_in = inside(curr);
                if prev_in != curr_in {
                    let k = (limit-component(prev,axis))/(component(curr,axis)-component(prev,axis));
                    let mut q = Vector2::default(); set_component(&mut q,axis,limit); set_component(&mut q,other_axis,component(prev,other_axis)+(component(curr,other_axis)-component(prev,other_axis))*k);
                    if n == 8 { return Self::default(); } output[n] = q; n+=1;
                }
                if curr_in { if n == 8 { return Self::default(); } output[n] = curr; n+=1; }
                prev = curr; prev_in = curr_in;
            }
            subject = output; count = n; if count == 0 { break; }
        }
        if count > 0 { return Self::from_points(&subject[..count]); }
        // Reverse containment test from the original implementation.
        let corners = [begin,Vector2::new(end.x,begin.y),end,Vector2::new(begin.x,end.y)];
        let mut inside_points = [Vector2::default();4]; let mut count = 0;
        for p in corners {
            let mut has_pos = false; let mut has_neg = false;
            for i in 0..4 { let cross = (xf[(i+1)%4]-xf[i]).cross(p-xf[i]); if cross > CMP_EPSILON {has_pos=true;} if cross < -CMP_EPSILON {has_neg=true;} if has_pos && has_neg {break;} }
            if !(has_pos && has_neg) { inside_points[count]=p; count+=1; }
        }
        Self::from_points(&inside_points[..count])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn v(x: Real,y: Real) -> Vector2 { Vector2::new(x,y) }
    #[test] fn borders_and_intersection() {
        let a=Rect2::new(v(0.0,0.0),v(2.0,2.0)); let b=Rect2::new(v(2.0,0.0),v(1.0,1.0));
        assert!(!a.intersects(b,false)); assert!(a.intersects(b,true)); assert!(!a.has_point(v(2.0,1.0))); assert_eq!(a.intersection(b),Rect2::default());
    }
    #[test] fn segment_ray() {
        let a=Rect2::new(v(0.0,0.0),v(2.0,2.0));
        assert_eq!(a.intersects_segment(v(-1.0,1.0),v(3.0,1.0)),Some((v(0.0,1.0),v(-1.0,0.0))));
        assert!(a.intersects_ray(v(1.0,1.0),v(1.0,0.0)).unwrap().is_equal_approx(v(2.0,1.0)));
        assert!(a.intersects_segment(v(-1.0,-1.0),v(-2.0,-2.0)).is_none());
    }
    #[test] fn points_polygon_and_optional_outputs() {
        let a=Rect2::new(v(0.0,0.0),v(2.0,2.0));
        assert_eq!(Rect2::from_points(&[v(2.0,1.0),v(-1.0,3.0),v(0.0,-2.0)]),Rect2::new(v(-1.0,-2.0),v(3.0,5.0)));
        assert!(a.intersects_filled_polygon(&[v(-1.0,-1.0),v(3.0,-1.0),v(3.0,3.0),v(-1.0,3.0)]));
        assert!(!a.intersects_filled_polygon(&[v(5.0,5.0),v(6.0,5.0),v(6.0,6.0),v(5.0,6.0)]));
        let from=v(-1.0,1.0); let to=v(3.0,1.0);
        unsafe { assert!(godot_rect2_intersects_segment(&a,&from,&to,std::ptr::null_mut(),std::ptr::null_mut())); }
        let mut result=v(8.0,9.0); let miss=v(-2.0,1.0);
        unsafe { assert!(!godot_rect2_intersects_segment(&a,&from,&miss,&mut result,std::ptr::null_mut())); }
        assert_eq!(result,v(8.0,9.0));
    }
    #[test] fn transformed_intersection() {
        let a=Rect2::new(v(0.0,0.0),v(4.0,4.0)); let b=Rect2::new(v(0.0,0.0),v(2.0,2.0));
        let t=Transform2D::default().translated(v(3.0,1.0));
        assert_eq!(a.intersection_transformed(t,b),Rect2::new(v(3.0,1.0),v(1.0,2.0)));
        let t=Transform2D::from_rotation(0.3,v(1.0,1.0)); assert!(a.intersects_transformed(t,b)); assert!(a.intersection_transformed(t,b).get_area()>0.0);
    }
}

// C ABI: required pointers must be valid and aligned; optional outputs may be null.
#[no_mangle]
pub unsafe extern "C" fn godot_rect2_intersects(this: *const Rect2, other: *const Rect2, borders: bool) -> bool { let s = *this; let other = *other; s.intersects(other, borders) }

#[no_mangle]
pub unsafe extern "C" fn godot_rect2_encloses(this: *const Rect2, other: *const Rect2) -> bool { let s = *this; let other = *other; s.encloses(other) }

#[no_mangle]
pub unsafe extern "C" fn godot_rect2_intersection(this: *const Rect2, other: *const Rect2, out: *mut Rect2) { let s = *this; let other = *other; out.write(s.intersection(other)); }

#[no_mangle]
pub unsafe extern "C" fn godot_rect2_merge(this: *const Rect2, other: *const Rect2, out: *mut Rect2) { let s = *this; let other = *other; out.write(s.merge(other)); }

#[no_mangle]
pub unsafe extern "C" fn godot_rect2_has_point(this: *const Rect2, point: *const Vector2) -> bool { let s = *this; let point = *point; s.has_point(point) }

#[no_mangle]
pub unsafe extern "C" fn godot_rect2_grow_individual(this: *const Rect2, left: Real, top: Real, right: Real, bottom: Real, out: *mut Rect2) { let s = *this; out.write(s.grow_individual(left, top, right, bottom)); }

#[no_mangle]
pub unsafe extern "C" fn godot_rect2_expand_to(this: *mut Rect2, point: *const Vector2) { let s = *this; let point = *point; this.write(s.expanded(point)); }

#[no_mangle]
pub unsafe extern "C" fn godot_rect2_is_equal_approx(this: *const Rect2, other: *const Rect2) -> bool { let s = *this; let other = *other; s.position.is_equal_approx(other.position) && s.size.is_equal_approx(other.size) }

#[no_mangle]
pub unsafe extern "C" fn godot_rect2_is_same(this: *const Rect2, other: *const Rect2) -> bool { let s = *this; let other = *other; s.position.is_same(other.position) && s.size.is_same(other.size) }

#[no_mangle]
pub unsafe extern "C" fn godot_rect2_is_finite(this: *const Rect2) -> bool { let s = *this; s.position.is_finite() && s.size.is_finite() }

#[no_mangle]
pub unsafe extern "C" fn godot_rect2_intersects_transformed(this: *const Rect2, transform: *const Transform2D, other: *const Rect2) -> bool { let s = *this; let transform = *transform; let other = *other; s.intersects_transformed(transform, other) }

#[no_mangle]
pub unsafe extern "C" fn godot_rect2_intersection_transformed(this: *const Rect2, transform: *const Transform2D, other: *const Rect2, out: *mut Rect2) { let s = *this; let transform = *transform; let other = *other; out.write(s.intersection_transformed(transform, other)); }

#[no_mangle]
pub unsafe extern "C" fn godot_rect2_intersects_segment(this: *const Rect2, from: *const Vector2, to: *const Vector2, pos: *mut Vector2, normal: *mut Vector2) -> bool {
    if let Some((p,n)) = (*this).intersects_segment(*from,*to) { if !normal.is_null() { normal.write(n); } if !pos.is_null() { pos.write(p); } true } else { false }
}

#[no_mangle]
pub unsafe extern "C" fn godot_rect2_intersects_ray(this: *const Rect2, from: *const Vector2, dir: *const Vector2, pos: *mut Vector2) -> bool {
    if let Some(p) = (*this).intersects_ray(*from,*dir) { if !pos.is_null() { pos.write(p); } true } else { false }
}

#[no_mangle]
pub unsafe extern "C" fn godot_rect2_distance_to(this: *const Rect2, point: *const Vector2) -> Real { let s = *this; let point = *point; s.distance_to(point) }

#[no_mangle]
pub unsafe extern "C" fn godot_rect2_intersects_filled_polygon(this: *const Rect2, points: *const Vector2, count: i32) -> bool {
    if count <= 0 { return true; }
    if points.is_null() || (count as usize) > (isize::MAX as usize)/std::mem::size_of::<Vector2>() {return false;}
    (*this).intersects_filled_polygon(std::slice::from_raw_parts(points,count as usize))
}

#[no_mangle]
pub unsafe extern "C" fn godot_rect2_from_points(points: *const Vector2, count: i32, out: *mut Rect2) {
    if count <= 0 || points.is_null() || (count as usize) > (isize::MAX as usize)/std::mem::size_of::<Vector2>() {out.write(Rect2::default());return;}
    let value=Rect2::from_points(std::slice::from_raw_parts(points,count as usize)); out.write(value);
}
