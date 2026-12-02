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
fn approx(a:f32,b:f32)->bool { let eps=crate::math_defs::CMP_EPSILON as f32; let mut t=eps*a.abs(); if t<eps {t=eps;} a==b || (a-b).abs()<t }
impl Color {
 pub fn channels(self)->[f32;4] { [self.r,self.g,self.b,self.a] }
 pub fn from_array([r,g,b,a]:[f32;4])->Self { Self{r,g,b,a} }
 pub fn v(self)->f32 { max(max(self.r,self.g),self.b) }
 fn min(self)->f32 { min(min(self.r,self.g),self.b) }
 pub fn s(self)->f32 { let v=self.v(); if v!=0.0 {(v-self.min())/v} else {0.0} }
 pub fn h(self)->f32 { let v=self.v(); let d=v-self.min(); if d==0.0 {return 0.0;} let mut h=if self.r==v {(self.g-self.b)/d} else if self.g==v {2.0+(self.b-self.r)/d} else {4.0+(self.r-self.g)/d}; h/=6.0; if h<0.0 {h+=1.0;} h }
 pub fn hsv(h:f32,s:f32,v:f32,a:f32)->Self { if s==0.0 {return Self{r:v,g:v,b:v,a};} let h=(h*6.0)%6.0; let i=h.floor() as i32; let f=h-i as f32; let p=v*(1.0-s); let q=v*(1.0-s*f); let t=v*(1.0-s*(1.0-f)); let [r,g,b]=match i {0=>[v,t,p],1=>[q,v,p],2=>[p,v,t],3=>[p,q,v],4=>[t,p,v],_=>[v,p,q]}; Self{r,g,b,a} }
}
#[path = "ok_color.rs"]
pub mod ok_color;

impl Color {
    pub fn to_rgba32(self) -> u32 { self.pack8([0, 1, 2, 3]) }
    pub fn to_argb32(self) -> u32 { self.pack8([3, 0, 1, 2]) }
    pub fn to_abgr32(self) -> u32 { self.pack8([3, 2, 1, 0]) }
    pub fn to_rgba64(self) -> u64 { self.pack16([0, 1, 2, 3]) }
    pub fn to_argb64(self) -> u64 { self.pack16([3, 0, 1, 2]) }
    pub fn to_abgr64(self) -> u64 { self.pack16([3, 2, 1, 0]) }
    fn pack8(self, order: [usize; 4]) -> u32 {
        let values = self.channels();
        order.into_iter().fold(0, |acc, i| (acc << 8) | quantize(values[i], 255.0) as u32)
    }
    fn pack16(self, order: [usize; 4]) -> u64 {
        let values = self.channels();
        order.into_iter().fold(0, |acc, i| (acc << 16) | quantize(values[i], 65535.0))
    }
    pub fn is_equal_approx(self, other: Self) -> bool {
        self.channels().into_iter().zip(other.channels()).all(|(x,y)| approx(x,y))
    }
    pub fn is_same(self, other: Self) -> bool {
        self.channels().into_iter().zip(other.channels()).all(|(x,y)| x == y || (x.is_nan() && y.is_nan()))
    }
    pub fn clamped(self, lo: Self, hi: Self) -> Self {
        let c = self.channels(); let lo = lo.channels(); let hi = hi.channels();
        Self::from_array(core::array::from_fn(|i| clamp(c[i],lo[i],hi[i])))
    }
    pub fn invert(&mut self) {
        self.r = 1.0 - self.r; self.g = 1.0 - self.g; self.b = 1.0 - self.b;
    }
    pub fn hex(v: u32) -> Self {
        Self::from_array(core::array::from_fn(|i| ((v >> (8 * (3 - i))) & 255) as f32 / 255.0))
    }
    pub fn hex64(v: u64) -> Self {
        Self::from_array(core::array::from_fn(|i| ((v >> (16 * (3 - i))) & 65535) as f32 / 65535.0))
    }
    pub fn from_rgbe9995(v: u32) -> Self {
        let m = 2.0f32.powf((v >> 27) as f32 - 15.0 - 9.0);
        Self { r:(v & 511) as f32*m, g:((v>>9)&511) as f32*m, b:((v>>18)&511) as f32*m, a:1.0 }
    }
    pub fn from_rgba8(r:i64,g:i64,b:i64,a:i64) -> Self {
        Self::from_array([r,g,b,a].map(|x| x as f32 / 255.0))
    }
    pub fn lerp(self, to: Self, t: f32) -> Self {
        let a = self.channels(); let b = to.channels();
        Self::from_array(core::array::from_fn(|i| crate::math_funcs::f32_math::lerp(a[i], b[i], t)))
    }
    pub fn darkened(self, amount: f32) -> Self {
        Self {r:self.r * (1.0-amount), g:self.g * (1.0-amount), b:self.b * (1.0-amount), a:self.a}
    }
    pub fn lightened(self, amount: f32) -> Self {
        Self {r:self.r+(1.0-self.r)*amount, g:self.g+(1.0-self.g)*amount, b:self.b+(1.0-self.b)*amount, a:self.a}
    }
    pub fn luminance(self) -> f32 { 0.2126*self.r + 0.7152*self.g + 0.0722*self.b }

    pub fn blend(self, over: Self) -> Self {
        let sa = 1.0 - over.a;
        let alpha = self.a * sa + over.a;
        if alpha == 0.0 { return Self::from_array([0.0; 4]); }
        Self {
            r: (self.r * self.a * sa + over.r * over.a) / alpha,
            g: (self.g * self.a * sa + over.g * over.a) / alpha,
            b: (self.b * self.a * sa + over.b * over.a) / alpha,
            a: alpha,
        }
    }
    pub fn srgb_to_linear(self) -> Self {
        // Preserve the original C++ double constants in the nonlinear branch.
        fn convert(v: f32) -> f32 {
            if v < 0.04045 { v * (1.0f32 / 12.92) }
            else { (((v as f64 + 0.055) * (1.0 / (1.0 + 0.055))) as f32).powf(2.4) }
        }
        Self { r:convert(self.r),g:convert(self.g),b:convert(self.b),a:self.a }
    }
    pub fn linear_to_srgb(self) -> Self {
        fn convert(v: f32) -> f32 {
            if v < 0.0031308 { 12.92 * v }
            else { ((1.0f64 + 0.055) * v.powf(1.0f32 / 2.4) as f64 - 0.055) as f32 }
        }
        Self { r:convert(self.r),g:convert(self.g),b:convert(self.b),a:self.a }
    }
    pub fn to_rgbe9995(self) -> u32 {
        // Same bias/rounding bit algorithm as the DirectX-derived C++ method.
        let r = clamp(self.r, 0.0, 65408.0);
        let g = clamp(self.g, 0.0, 65408.0);
        let b = clamp(self.b, 0.0, 65408.0);
        let channel = max(max(r,g),max(b,1.0 / 65536.0));
        let e = channel.to_bits().wrapping_add(0x07804000) & 0x7f800000;
        let bias = f32::from_bits(e);
        (e << 4).wrapping_add(0x10000000) | ((b+bias).to_bits()<<18) | ((g+bias).to_bits()<<9) | ((r+bias).to_bits()&511)
    }
    pub fn from_ok_hsl(h: f32, s: f32, l: f32, alpha: f32) -> Self {
        let [r,g,b] = ok_color::okhsl_to_srgb(h,s,l);
        Self {r,g,b,a:alpha}.clamped(Self::from_array([0.0;4]), Self::from_array([1.0;4]))
    }
    pub fn from_ok_hsv(h: f32, s: f32, v: f32, alpha: f32) -> Self {
        let [r,g,b] = ok_color::okhsv_to_srgb(h,s,v);
        Self {r,g,b,a:alpha}.clamped(Self::from_array([0.0;4]), Self::from_array([1.0;4]))
    }
    pub fn to_ok_hsl(self) -> [f32; 3] {
        ok_color::srgb_to_okhsl([self.r,self.g,self.b]).map(|v| if v.is_nan() {0.0} else {clamp(v,0.0,1.0)})
    }
}

#[cfg(test)] mod tests { use super::*; #[test] fn hsv_primary(){assert_eq!(Color::hsv(0.0,1.0,1.0,0.5),Color{r:1.0,g:0.0,b:0.0,a:0.5});} #[test] fn packed(){let c=Color{r:1.0,g:0.0,b:0.0,a:1.0}; assert_eq!(unsafe{godot_color_to_rgba32(&c)},0xff0000ff);} }


#[cfg(test)]
mod color_foundation_tests {
    use super::*;
    #[test]
    fn rgb9e5_reference_values() {
        let white = Color::from_array([1.0; 4]);
        assert_eq!(white.to_rgbe9995(), 0x84020100);
        assert_eq!(Color::from_rgbe9995(white.to_rgbe9995()), white);
        assert_eq!(Color::default().to_rgbe9995(), 0);
    }
    #[test]
    fn linear_roundtrip() {
        let c = Color::from_array([0.2,0.5,0.8,0.3]);
        assert!(c.is_equal_approx(c.srgb_to_linear().linear_to_srgb()));
        assert_eq!(c.srgb_to_linear().a,c.a);
    }
    #[test]
    fn hsl_alpha_and_unicode_hex() {
        let c = Color::from_ok_hsl(0.5,0.9,0.0,0.3);
        assert_eq!(c,Color::from_array([0.0,0.0,0.0,0.3]));
        assert_eq!(unsafe { godot_color_hex_digit(0x130) },-1);
    }
}

#[path = "../ffi/color.rs"]
pub mod ffi;
pub use self::ffi::*;
