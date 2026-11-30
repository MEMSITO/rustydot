//**************************************************************************
//  rect2i.rs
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

use crate::vector2i::Vector2i;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect2i { pub position: Vector2i, pub size: Vector2i }
const _: () = assert!(std::mem::size_of::<Rect2i>() == 4 * std::mem::size_of::<i32>());
const _: () = assert!(std::mem::align_of::<Rect2i>() == std::mem::align_of::<i32>());
const _: () = assert!(std::mem::offset_of!(Rect2i, position) == 0);
const _: () = assert!(std::mem::offset_of!(Rect2i, size) == std::mem::size_of::<Vector2i>());

// Signed overflow is explicitly wrapping, avoiding a panic at the C ABI in debug builds.
#[inline] fn add(a: Vector2i,b: Vector2i) -> Vector2i { Vector2i::new(a.x.wrapping_add(b.x),a.y.wrapping_add(b.y)) }
#[inline] fn sub(a: Vector2i,b: Vector2i) -> Vector2i { Vector2i::new(a.x.wrapping_sub(b.x),a.y.wrapping_sub(b.y)) }
#[inline] fn min(a: Vector2i,b: Vector2i) -> Vector2i { Vector2i::new(a.x.min(b.x),a.y.min(b.y)) }
#[inline] fn max(a: Vector2i,b: Vector2i) -> Vector2i { Vector2i::new(a.x.max(b.x),a.y.max(b.y)) }
impl Rect2i {
    pub const fn new(position: Vector2i,size: Vector2i) -> Self { Self { position,size } }
    pub fn end(self) -> Vector2i { add(self.position,self.size) }
    #[inline] pub fn get_position(&self) -> Vector2i { self.position }
    #[inline] pub fn set_position(&mut self, position: Vector2i) { self.position=position; }
    #[inline] pub fn get_size(&self) -> Vector2i { self.size }
    #[inline] pub fn set_size(&mut self, size: Vector2i) { self.size=size; }
    #[inline] pub fn get_end(self) -> Vector2i { self.end() }
    #[inline] pub fn set_end(&mut self, end: Vector2i) { self.size=sub(end,self.position); }
    #[inline] pub fn expand(self, point: Vector2i) -> Self { self.expanded(point) }
    #[inline] pub fn expand_to(&mut self, point: Vector2i) { *self=self.expanded(point); }
    #[inline] pub fn grow_by(&mut self, amount: i32) { *self=self.grow(amount); }
    // Godot Side values: LEFT=0, TOP=1, RIGHT=2, BOTTOM=3.
    pub fn grow_side(self, side: u32, amount: i32) -> Self {
        let zero = 0;
        self.grow_individual(if side==0 {amount} else {zero},if side==1 {amount} else {zero},if side==2 {amount} else {zero},if side==3 {amount} else {zero})
    }
    pub fn get_area(self) -> i32 { self.size.x.wrapping_mul(self.size.y) }
    pub fn get_center(self) -> Vector2i { add(self.position,Vector2i::new(self.size.x/2,self.size.y/2)) }
    pub fn has_area(self) -> bool {self.size.x>0 && self.size.y>0}
    pub fn grow(self,amount:i32) -> Self {self.grow_individual(amount,amount,amount,amount)}
    pub fn abs(self) -> Self {Self::new(add(self.position,min(self.size,Vector2i::default())),Vector2i::new(self.size.x.wrapping_abs(),self.size.y.wrapping_abs()))}
    pub fn intersects(self,other: Self) -> bool {
        let a=self.end(); let b=other.end();
        !(self.position.x>=b.x || a.x<=other.position.x || self.position.y>=b.y || a.y<=other.position.y)
    }
    pub fn encloses(self,other: Self) -> bool {
        let a=self.end(); let b=other.end();
        other.position.x>=self.position.x && other.position.y>=self.position.y && b.x<=a.x && b.y<=a.y
    }
    pub fn intersection(self,other: Self) -> Self {
        if !self.intersects(other) {return Self::default();}
        let p=max(other.position,self.position); Self::new(p,sub(min(other.end(),self.end()),p))
    }
    pub fn merge(self,other: Self) -> Self {
        let p=min(other.position,self.position); Self::new(p,sub(max(other.end(),self.end()),p))
    }
    pub fn has_point(self,p: Vector2i) -> bool {
        let e=self.end(); !(p.x<self.position.x || p.y<self.position.y || p.x>=e.x || p.y>=e.y)
    }
    pub fn grow_individual(self,left: i32,top: i32,right: i32,bottom: i32) -> Self {
        Self::new(Vector2i::new(self.position.x.wrapping_sub(left),self.position.y.wrapping_sub(top)),Vector2i::new(self.size.x.wrapping_add(left.wrapping_add(right)),self.size.y.wrapping_add(top.wrapping_add(bottom))))
    }
    pub fn expanded(self,p: Vector2i) -> Self {
        let begin=min(self.position,p); let end=max(self.end(),p); Self::new(begin,sub(end,begin))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn v(x:i32,y:i32)->Vector2i {Vector2i::new(x,y)}
    #[test] fn operations() {
        let a=Rect2i::new(v(0,0),v(4,4)); let b=Rect2i::new(v(2,2),v(4,4));
        assert_eq!(a.intersection(b),Rect2i::new(v(2,2),v(2,2)));
        assert_eq!(a.merge(b),Rect2i::new(v(0,0),v(6,6)));
        assert!(!a.has_point(v(4,0))); assert!(a.has_point(v(0,0)));
        assert_eq!(a.grow_individual(1,2,3,4),Rect2i::new(v(-1,-2),v(8,10)));
        assert_eq!(a.expanded(v(-1,5)),Rect2i::new(v(-1,0),v(5,5)));
    }
}

// C ABI: required pointers must be valid and aligned; optional outputs may be null.
#[no_mangle]
pub unsafe extern "C" fn godot_rect2i_intersects(this: *const Rect2i, other: *const Rect2i) -> bool { let s = *this; let other = *other; s.intersects(other) }

#[no_mangle]
pub unsafe extern "C" fn godot_rect2i_encloses(this: *const Rect2i, other: *const Rect2i) -> bool { let s = *this; let other = *other; s.encloses(other) }

#[no_mangle]
pub unsafe extern "C" fn godot_rect2i_intersection(this: *const Rect2i, other: *const Rect2i, out: *mut Rect2i) { let s = *this; let other = *other; out.write(s.intersection(other)); }

#[no_mangle]
pub unsafe extern "C" fn godot_rect2i_merge(this: *const Rect2i, other: *const Rect2i, out: *mut Rect2i) { let s = *this; let other = *other; out.write(s.merge(other)); }

#[no_mangle]
pub unsafe extern "C" fn godot_rect2i_has_point(this: *const Rect2i, point: *const Vector2i) -> bool { let s = *this; let point = *point; s.has_point(point) }

#[no_mangle]
pub unsafe extern "C" fn godot_rect2i_grow_individual(this: *const Rect2i, left: i32, top: i32, right: i32, bottom: i32, out: *mut Rect2i) { let s = *this; out.write(s.grow_individual(left, top, right, bottom)); }

#[no_mangle]
pub unsafe extern "C" fn godot_rect2i_expand_to(this: *mut Rect2i, point: *const Vector2i) { let s = *this; let point = *point; this.write(s.expanded(point)); }
