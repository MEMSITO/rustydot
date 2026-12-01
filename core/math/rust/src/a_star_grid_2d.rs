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

use crate::aabb::Real;
type P = (i32,i32);
// Godot owns the padded, row-major mask. No allocation or callback per cell.
struct Mask<'a> { cells: &'a [bool], ox:i32, oy:i32, width:i32, height:i32 }
impl Mask<'_> {
    fn walkable(&self,p:P)->bool {
        let x=i64::from(p.0)-i64::from(self.ox);let y=i64::from(p.1)-i64::from(self.oy);
        if x<0||y<0||x>=i64::from(self.width)||y>=i64::from(self.height) {return false;}
        let index=(y+1)*(i64::from(self.width)+2)+x+1;
        usize::try_from(index).ok().and_then(|i|self.cells.get(i)).map_or(false,|&solid|!solid)
    }
}
unsafe fn make_mask<'a>(mask:*const bool,len:usize,ox:i32,oy:i32,width:i32,height:i32)->Mask<'a> {
    let cells=if len==0 {&[]} else {std::slice::from_raw_parts(mask,len)};
    Mask{cells,ox,oy,width,height}
}
#[inline] fn add(a:P,b:P)->P {(a.0.wrapping_add(b.0),a.1.wrapping_add(b.1))}
#[inline] fn sub(a:P,b:P)->P {(a.0.wrapping_sub(b.0),a.1.wrapping_sub(b.1))}
#[no_mangle]
pub extern "C" fn godot_astar_grid_heuristic(kind:i32,x:i32,y:i32,tx:i32,ty:i32)->Real {
    let dx=tx.wrapping_sub(x).wrapping_abs() as Real;
    let dy=ty.wrapping_sub(y).wrapping_abs() as Real;
    match kind { 0=>(dx*dx+dy*dy).sqrt(), 1=>dx+dy,
        2=>{ let f=(std::f64::consts::SQRT_2-1.0) as Real; if dx<dy {f*dx+dy} else {f*dy+dx} },
        3=>if dx>dy {dx} else {dy}, _=>0.0 }
}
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
#[no_mangle]
pub unsafe extern "C" fn godot_astar_grid_jump(mask:*const bool,mask_len:usize,ox:i32,oy:i32,width:i32,height:i32,mode:i32,fx:i32,fy:i32,tx:i32,ty:i32,ex:i32,ey:i32,rx:*mut i32,ry:*mut i32)->bool {
    let mask=make_mask(mask,mask_len,ox,oy,width,height); let w=|p:P|mask.walkable(p);
    if let Some(p)=jump(&w,mode,(fx,fy),(tx,ty),(ex,ey)) {*rx=p.0;*ry=p.1;true} else {false}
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
#[no_mangle]
pub unsafe extern "C" fn godot_astar_grid_neighbors(mask:*const bool,mask_len:usize,ox:i32,oy:i32,width:i32,height:i32,mode:i32,x:i32,y:i32,out:*mut i32)->usize {
    let mask=make_mask(mask,mask_len,ox,oy,width,height); let w=|p:P|mask.walkable(p);let (points,count)=neighbors(&w,mode,(x,y));
    for (i,p) in points[..count].iter().enumerate() {*out.add(i*2)=p.0;*out.add(i*2+1)=p.1;}
    count
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn cardinal_jump() {let w=|p:P|p.0>=0&&p.0<5&&p.1==0;assert_eq!(jump(&w,1,(0,0),(1,0),(4,0)),Some((4,0)));}
    #[test] fn diagonal_modes() {let w=|p:P|p!=(1,0)&&p.0.abs()<=1&&p.1.abs()<=1;let (a,n)=neighbors(&w,3,(0,0));assert!(!a[..n].contains(&(1,1)));let (b,n)=neighbors(&w,2,(0,0));assert!(b[..n].contains(&(1,1)));assert_eq!(neighbors(&w,1,(0,0)).1,3);}
}
