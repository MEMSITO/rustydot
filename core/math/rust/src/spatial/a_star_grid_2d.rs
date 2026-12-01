//**************************************************************************
//  a_star_grid_2d.rs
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

//
// a_star_grid_2d.cpp
//
// This file is part of:
// RUSTYDOT ENGINE
// https://godotengine.org
//
// Copyright (c) 2026-present Rustydot Engine contributors
// (see RUSTYDOT_AUTHORS.md)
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
//

use crate::math_defs::Real;
type P = (i32,i32);
// Borrow the padded, row-major mask; GridStorage owns it for AStarGrid2D.
struct Mask<'a> { cells: &'a [bool], ox:i32, oy:i32, width:i32, height:i32 }
impl Mask<'_> {
    fn walkable(&self,p:P)->bool {
        let x=i64::from(p.0)-i64::from(self.ox);let y=i64::from(p.1)-i64::from(self.oy);
        if x<0||y<0||x>=i64::from(self.width)||y>=i64::from(self.height) {return false;}
        let index=(y+1)*(i64::from(self.width)+2)+x+1;
        usize::try_from(index).ok().and_then(|i|self.cells.get(i)).map_or(false,|&solid|!solid)
    }
}

#[inline] fn add(a:P,b:P)->P {(a.0.wrapping_add(b.0),a.1.wrapping_add(b.1))}
#[inline] fn sub(a:P,b:P)->P {(a.0.wrapping_sub(b.0),a.1.wrapping_sub(b.1))}

fn forced(w:&impl Fn(P)->bool, end:P, p:P, d:P, inclusive:bool)->Option<P> {
    if d==(0,0) {return None;}
    let mut o=if inclusive {add(p,d)} else {p};
    let mut l=sub(p,(d.1,d.0)); let mut r=add(p,(d.1,d.0));
    let mut lw=false; let mut rw=false;
    while w(o) {
        if o==end {return Some(end);}
        let lp=lw||w(l); let rp=rw||w(r);
        l=add(l,d); r=add(r,d); lw=w(l); rw=w(r);
        if (lw&&!lp)||(rw&&!rp) {return Some(o);}
        o=add(o,d);
    }
    None
}
fn jump(w:&impl Fn(P)->bool,mode:i32,from:P,mut to:P,end:P)->Option<P> {
    let (dx,dy)=sub(to,from); let d=(dx,dy);
    if d==(0,0) {return None;}
    match mode {
        0|2=>{
            if dx==0||dy==0 {return forced(w,end,to,d,false);}
            while w(to)&&(mode==0||w(sub(to,(0,dy)))||w(sub(to,(dx,0)))) {
                if to==end {return Some(end);}
                if (w(add(sub(to,(dx,0)),(0,dy)))&&!w(sub(to,(dx,0))))||
                    (w(add(sub(to,(0,dy)),(dx,0)))&&!w(sub(to,(0,dy)))) {return Some(to);}
                if forced(w,end,add(to,(dx,0)),(dx,0),false).is_some()||forced(w,end,add(to,(0,dy)),(0,dy),false).is_some() {return Some(to);}
                to=add(to,d);
            }
        },
        3=>{
            if dx==0||dy==0 {return forced(w,end,from,d,true);}
            while w(to)&&w(sub(to,(0,dy)))&&w(sub(to,(dx,0))) {
                if to==end {return Some(end);}
                if (w(add(to,d))&&!w(add(to,(0,dy))))||!w(add(to,(dx,0))) {return Some(to);}
                if forced(w,end,to,(dx,0),false).is_some()||forced(w,end,to,(0,dy),false).is_some() {return Some(to);}
                to=add(to,d);
            }
        },
        _=>{
            if dy==0 {return forced(w,end,from,(dx,0),true);}
            while w(to) {
                if to==end {return Some(end);}
                if (w(add(to,(-1,0)))&&!w(sub(add(to,(-1,0)),(0,dy))))||
                    (w(add(to,(1,0)))&&!w(sub(add(to,(1,0)),(0,dy)))) {return Some(to);}
                if forced(w,end,to,(1,0),true).is_some()||forced(w,end,to,(-1,0),true).is_some() {return Some(to);}
                to=add(to,(0,dy));
            }
        }
    }
    None
}

fn neighbors(w:&impl Fn(P)->bool,mode:i32,p:P)->([P;8],usize) {
    let mut out=[(0,0);8];let mut count=0;
    let cardinal=[(0,-1),(1,0),(0,1),(-1,0)];
    let ok=cardinal.map(|d|w(add(p,d)));
    for (i,d) in cardinal.into_iter().enumerate() {if ok[i] {out[count]=add(p,d);count+=1;}}
    for (i,d) in [(-1,-1),(1,-1),(1,1),(-1,1)].into_iter().enumerate() {
        let a=ok[(i+3)%4];let b=ok[i];
        let allowed=match mode {0=>true,2=>a||b,3=>a&&b,_=>false};
        let q=add(p,d); if allowed&&w(q) {out[count]=q;count+=1;}
    }
    (out,count)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn cardinal_jump() {let w=|p:P|p.0>=0&&p.0<5&&p.1==0;assert_eq!(jump(&w,1,(0,0),(1,0),(4,0)),Some((4,0)));}
    #[test] fn diagonal_modes() {let w=|p:P|p!=(1,0)&&p.0.abs()<=1&&p.1.abs()<=1;let (a,n)=neighbors(&w,3,(0,0));assert!(!a[..n].contains(&(1,1)));let (b,n)=neighbors(&w,2,(0,0));assert!(b[..n].contains(&(1,1)));assert_eq!(neighbors(&w,1,(0,0)).1,3);}
}

#[path = "../ffi/a_star_grid_2d.rs"]
pub mod ffi;
pub use self::ffi::*;


/// Stable, row-major grid storage. C++ borrows the two buffers until the grid
/// is rebuilt or destroyed; neither buffer may be resized while borrowed.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct GridPoint {
    pub id: crate::vector2i::Vector2i,
    pub pos: crate::vector2::Vector2,
    pub weight_scale: Real,
    pub prev_point: *mut GridPoint,
}

pub struct GridStorage {
    pub(crate) points: Box<[GridPoint]>,
    pub(crate) solid: Box<[bool]>,
}

impl GridStorage {
    pub fn new(ox: i32, oy: i32, width: i32, height: i32, offset: crate::vector2::Vector2,
               cell: crate::vector2::Vector2, shape: i32) -> Option<Self> {
        use crate::{vector2::Vector2, vector2i::Vector2i};
        if width < 0 || height < 0 { return None; }
        ox.checked_add(width)?;
        oy.checked_add(height)?;
        let w = width as usize;
        let h = height as usize;
        let count = w.checked_mul(h)?;
        let stride = w.checked_add(2)?;
        let mask_count = stride.checked_mul(h.checked_add(2)?)?;
        let mut points = Vec::new();
        points.try_reserve_exact(count).ok()?;
        let mut solid = Vec::new();
        solid.try_reserve_exact(mask_count).ok()?;
        solid.resize(mask_count, true);
        let half = Vector2::new(cell.x / 2.0, cell.y / 2.0);
        for row in 0..h {
            let y = oy + row as i32;
            for col in 0..w {
                let x = ox + col as i32;
                let pos = match shape {
                    1 => offset + (half + Vector2::new(x.wrapping_add(y) as Real * half.x, y.wrapping_sub(x) as Real * half.y)),
                    2 => offset + (half + Vector2::new(x.wrapping_sub(y) as Real * half.x, x.wrapping_add(y) as Real * half.y)),
                    0 => offset + Vector2::new(x as Real * cell.x, y as Real * cell.y),
                    _ => offset,
                };
                points.push(GridPoint { id: Vector2i::new(x, y), pos, weight_scale: 1.0, prev_point: std::ptr::null_mut() });
                solid[(row + 1) * stride + col + 1] = false;
            }
        }
        Some(Self { points: points.into_boxed_slice(), solid: solid.into_boxed_slice() })
    }
}

#[cfg(test)]
mod storage_tests {
    use super::*;
    use crate::vector2::Vector2;
    #[test]
    fn row_major_padded_mask_and_positions() {
        let grid = GridStorage::new(-2, 4, 3, 2, Vector2::new(1.0, 2.0), Vector2::new(4.0, 6.0), 0).unwrap();
        assert_eq!(grid.points.len(), 6);
        assert_eq!(grid.points[4].id, crate::vector2i::Vector2i::new(-1, 5));
        assert_eq!(grid.points[4].pos, Vector2::new(-3.0, 32.0));
        assert!(grid.points[4].prev_point.is_null());
        assert_eq!(grid.solid.as_ref(), &[true,true,true,true,true,true,false,false,false,true,true,false,false,false,true,true,true,true,true,true]);
    }
    #[test]
    fn isometric_and_empty() {
        let grid = GridStorage::new(2, 1, 1, 1, Vector2::new(1.0, 2.0), Vector2::new(4.0, 6.0), 1).unwrap();
        assert_eq!(grid.points[0].pos, Vector2::new(9.0, 2.0));
        let empty = GridStorage::new(0, 0, 0, 2, Vector2::default(), Vector2::default(), 0).unwrap();
        assert!(empty.points.is_empty());
        assert_eq!(empty.solid.len(), 8);
        assert!(empty.solid.iter().all(|&v| v));
        assert!(GridStorage::new(0, 0, -1, 1, Vector2::default(), Vector2::default(), 0).is_none());
    }
}
