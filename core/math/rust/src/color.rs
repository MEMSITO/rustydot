//**************************************************************************
//  color.rs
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

/**************************************************************************/
/*  color.cpp                                                             */
/**************************************************************************/
/*                         This file is part of:                          */
/*                             RUSTYDOT ENGINE                            */
/*                        https://godotengine.org                         */
/**************************************************************************/
/* Copyright (c) 2026-present Rustydot Engine contributors                */
/*                                          (see RUSTYDOT_AUTHORS.md)     */
/* Copyright (c) 2014-present Godot Engine contributors (see AUTHORS.md). */
/* Copyright (c) 2007-2014 Juan Linietsky, Ariel Manzur.                  */
/*                                                                        */
/* Permission is hereby granted, free of charge, to any person obtaining  */
/* a copy of this software and associated documentation files (the        */
/* "Software"), to deal in the Software without restriction, including    */
/* without limitation the rights to use, copy, modify, merge, publish,    */
/* distribute, sublicense, and/or sell copies of the Software, and to     */
/* permit persons to whom the Software is furnished to do so, subject to  */
/* the following conditions:                                              */
/*                                                                        */
/* The above copyright notice and this permission notice shall be         */
/* included in all copies or substantial portions of the Software.        */
/*                                                                        */
/* THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,        */
/* EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF     */
/* MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. */
/* IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY   */
/* CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,   */
/* TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE      */
/* SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.                 */
/**************************************************************************/
// Altered Rust port for Rustydot.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color { pub r:f32, pub g:f32, pub b:f32, pub a:f32 }
impl Default for Color { fn default()->Self { Self {r:0.0,g:0.0,b:0.0,a:1.0} } }
const _: () = assert!(std::mem::size_of::<Color>() == 16);
fn min(a:f32,b:f32)->f32 { if a<b {a} else {b} }
fn max(a:f32,b:f32)->f32 { if a>b {a} else {b} }
fn clamp(v:f32,lo:f32,hi:f32)->f32 { if v<lo {lo} else if v>hi {hi} else {v} }
fn quantize(v:f32,scale:f32)->u64 { (v*scale).round() as i64 as u64 & scale as u64 }
fn approx(a:f32,b:f32)->bool { let eps=crate::aabb::CMP_EPSILON as f32; let mut t=eps*a.abs(); if t<eps {t=eps;} a==b || (a-b).abs()<t }
impl Color {
 pub fn channels(self)->[f32;4] { [self.r,self.g,self.b,self.a] }
 pub fn from_array([r,g,b,a]:[f32;4])->Self { Self{r,g,b,a} }
 pub fn v(self)->f32 { max(max(self.r,self.g),self.b) }
 fn min(self)->f32 { min(min(self.r,self.g),self.b) }
 pub fn s(self)->f32 { let v=self.v(); if v!=0.0 {(v-self.min())/v} else {0.0} }
 pub fn h(self)->f32 { let v=self.v(); let d=v-self.min(); if d==0.0 {return 0.0;} let mut h=if self.r==v {(self.g-self.b)/d} else if self.g==v {2.0+(self.b-self.r)/d} else {4.0+(self.r-self.g)/d}; h/=6.0; if h<0.0 {h+=1.0;} h }
 pub fn hsv(h:f32,s:f32,v:f32,a:f32)->Self { if s==0.0 {return Self{r:v,g:v,b:v,a};} let h=(h*6.0)%6.0; let i=h.floor() as i32; let f=h-i as f32; let p=v*(1.0-s); let q=v*(1.0-s*f); let t=v*(1.0-s*(1.0-f)); let [r,g,b]=match i {0=>[v,t,p],1=>[q,v,p],2=>[p,v,t],3=>[p,q,v],4=>[t,p,v],_=>[v,p,q]}; Self{r,g,b,a} }
}
#[cfg(test)] mod tests { use super::*; #[test] fn hsv_primary(){assert_eq!(Color::hsv(0.0,1.0,1.0,0.5),Color{r:1.0,g:0.0,b:0.0,a:0.5});} #[test] fn packed(){let c=Color{r:1.0,g:0.0,b:0.0,a:1.0}; assert_eq!(unsafe{godot_color_to_rgba32(&c)},0xff0000ff);} }
#[no_mangle]
pub unsafe extern "C" fn godot_color_to_rgba32(c: *const Color) -> u32 { let c = *c; ((quantize(c.r, 255.0) as u32) << 24) | ((quantize(c.g, 255.0) as u32) << 16) | ((quantize(c.b, 255.0) as u32) << 8) | ((quantize(c.a, 255.0) as u32) << 0) }

#[no_mangle]
pub unsafe extern "C" fn godot_color_to_argb32(c: *const Color) -> u32 { let c = *c; ((quantize(c.a, 255.0) as u32) << 24) | ((quantize(c.r, 255.0) as u32) << 16) | ((quantize(c.g, 255.0) as u32) << 8) | ((quantize(c.b, 255.0) as u32) << 0) }

#[no_mangle]
pub unsafe extern "C" fn godot_color_to_abgr32(c: *const Color) -> u32 { let c = *c; ((quantize(c.a, 255.0) as u32) << 24) | ((quantize(c.b, 255.0) as u32) << 16) | ((quantize(c.g, 255.0) as u32) << 8) | ((quantize(c.r, 255.0) as u32) << 0) }

#[no_mangle]
pub unsafe extern "C" fn godot_color_to_rgba64(c: *const Color) -> u64 { let c = *c; ((quantize(c.r, 65535.0) as u64) << 48) | ((quantize(c.g, 65535.0) as u64) << 32) | ((quantize(c.b, 65535.0) as u64) << 16) | ((quantize(c.a, 65535.0) as u64) << 0) }

#[no_mangle]
pub unsafe extern "C" fn godot_color_to_argb64(c: *const Color) -> u64 { let c = *c; ((quantize(c.a, 65535.0) as u64) << 48) | ((quantize(c.r, 65535.0) as u64) << 32) | ((quantize(c.g, 65535.0) as u64) << 16) | ((quantize(c.b, 65535.0) as u64) << 0) }

#[no_mangle]
pub unsafe extern "C" fn godot_color_to_abgr64(c: *const Color) -> u64 { let c = *c; ((quantize(c.a, 65535.0) as u64) << 48) | ((quantize(c.b, 65535.0) as u64) << 32) | ((quantize(c.g, 65535.0) as u64) << 16) | ((quantize(c.r, 65535.0) as u64) << 0) }

#[no_mangle]
pub unsafe extern "C" fn godot_color_get_h(c: *const Color) -> f32 { (*c).h() }

#[no_mangle]
pub unsafe extern "C" fn godot_color_get_s(c: *const Color) -> f32 { (*c).s() }

#[no_mangle]
pub unsafe extern "C" fn godot_color_get_v(c: *const Color) -> f32 { (*c).v() }

#[no_mangle]
pub unsafe extern "C" fn godot_color_set_hsv(h: f32, s: f32, v: f32, a: f32, out: *mut Color) { *out = Color::hsv(h,s,v,a); }

#[no_mangle]
pub unsafe extern "C" fn godot_color_is_equal_approx(c: *const Color, other: *const Color) -> bool { (*c).channels().into_iter().zip((*other).channels()).all(|(x,y)| approx(x,y)) }

#[no_mangle]
pub unsafe extern "C" fn godot_color_is_same(c: *const Color, other: *const Color) -> bool { (*c).channels().into_iter().zip((*other).channels()).all(|(x,y)| x == y || (x.is_nan() && y.is_nan())) }

#[no_mangle]
pub unsafe extern "C" fn godot_color_clamp(c: *const Color, lo: *const Color, hi: *const Color, out: *mut Color) { let c=(*c).channels(); let lo=(*lo).channels(); let hi=(*hi).channels(); *out=Color::from_array(std::array::from_fn(|i| clamp(c[i],lo[i],hi[i]))); }

#[no_mangle]
pub unsafe extern "C" fn godot_color_invert(out: *mut Color) { let c = &mut *out; c.r=1.0-c.r; c.g=1.0-c.g; c.b=1.0-c.b; }

#[no_mangle]
pub unsafe extern "C" fn godot_color_hex(v: u32, out: *mut Color) { *out=Color::from_array(std::array::from_fn(|i| ((v >> (8*(3-i))) & 255) as f32 / 255.0)); }

#[no_mangle]
pub unsafe extern "C" fn godot_color_hex64(v: u64, out: *mut Color) { *out=Color::from_array(std::array::from_fn(|i| ((v >> (16*(3-i))) & 65535) as f32 / 65535.0)); }

#[no_mangle]
pub unsafe extern "C" fn godot_color_from_rgbe9995(v: u32, out: *mut Color) { let m=2.0f32.powf((v>>27) as f32 - 15.0 - 9.0); *out=Color {r:(v&511) as f32*m,g:((v>>9)&511) as f32*m,b:((v>>18)&511) as f32*m,a:1.0}; }

#[no_mangle]
pub unsafe extern "C" fn godot_color_from_rgba8(r: i64, g: i64, b: i64, a: i64, out: *mut Color) { *out=Color::from_array([r,g,b,a].map(|x| x as f32/255.0)); }

#[no_mangle]
pub unsafe extern "C" fn godot_color_hex_digit(v: u32) -> i32 { match v as u8 { b'0'..=b'9' => (v as u8-b'0') as i32, b'a'..=b'f' => (v as u8-b'a'+10) as i32, b'A'..=b'F' => (v as u8-b'A'+10) as i32, _=>-1 } }

#[no_mangle]
pub unsafe extern "C" fn godot_color_html_byte(v: f32) -> u32 { clamp((v*255.0).round(),0.0,255.0) as u32 }
