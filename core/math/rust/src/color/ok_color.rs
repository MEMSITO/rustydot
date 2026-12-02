//**************************************************************************
//  ok_color.rs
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

// Rust port of the sRGB/OKLab/OKHSL/OKHSV conversion routines in
// thirdparty/misc/ok_color.h. The coefficients, f32 arithmetic, and gamut
// approximation are retained from the vendored version. Unused gamut-clipping
// entry points are not ported. Altered version for Rustydot.
// Copyright(c) 2021 Björn Ottosson
//
// Permission is hereby granted, free of charge, to any person obtaining a copy of
// this softwareand associated documentation files(the "Software"), to deal in
// the Software without restriction, including without limitation the rights to
// use, copy, modify, merge, publish, distribute, sublicense, and /or sell copies
// of the Software, and to permit persons to whom the Software is furnished to do
// so, subject to the following conditions :
// The above copyright noticeand this permission notice shall be included in all
// copies or substantial portions of the Software.
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

//! Perceptual color conversion, independent of engine real_t precision.

use core::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lab {
    pub l: f32,
    pub a: f32,
    pub b: f32,
}

pub type Rgb = [f32; 3];

#[derive(Clone, Copy)]
struct Lc {
    l: f32,
    c: f32,
}

#[derive(Clone, Copy)]
struct St {
    s: f32,
    t: f32,
}

struct Cs {
    c_0: f32,
    c_mid: f32,
    c_max: f32,
}

#[inline]
fn srgb_transfer_function(a: f32) -> f32 {
    if 0.0031308 >= a { 12.92 * a } else { 1.055 * a.powf(0.4166666666666667) - 0.055 }
}

#[inline]
fn srgb_transfer_function_inv(a: f32) -> f32 {
    if 0.04045 < a { ((a + 0.055) / 1.055).powf(2.4) } else { a / 12.92 }
}

pub fn linear_srgb_to_oklab([r, g, b]: Rgb) -> Lab {
    let l = 0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b;
    let m = 0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b;
    let s = 0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b;
    let (l_, m_, s_) = (l.cbrt(), m.cbrt(), s.cbrt());
    Lab {
        l: 0.2104542553 * l_ + 0.7936177850 * m_ - 0.0040720468 * s_,
        a: 1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_,
        b: 0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_,
    }
}

pub fn oklab_to_linear_srgb(c: Lab) -> Rgb {
    let l_ = c.l + 0.3963377774 * c.a + 0.2158037573 * c.b;
    let m_ = c.l - 0.1055613458 * c.a - 0.0638541728 * c.b;
    let s_ = c.l - 0.0894841775 * c.a - 1.2914855480 * c.b;
    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;
    [
        4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
        -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
        -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
    ]
}

// Maximum saturation for a normalized hue direction (a,b), one Halley step.
fn compute_max_saturation(a: f32, b: f32) -> f32 {
    let (k0, k1, k2, k3, k4, wl, wm, ws) = if -1.88170328 * a - 0.80936493 * b > 1.0 {
        (1.19086277, 1.76576728, 0.59662641, 0.75515197, 0.56771245, 4.0767416621, -3.3077115913, 0.2309699292)
    } else if 1.81444104 * a - 1.19445276 * b > 1.0 {
        (0.73956515, -0.45954404, 0.08285427, 0.12541070, 0.14503204, -1.2684380046, 2.6097574011, -0.3413193965)
    } else {
        (1.35733652, -0.00915799, -1.15130210, -0.50559606, 0.00692167, -0.0041960863, -0.7034186147, 1.7076147010)
    };
    let sat = k0 + k1 * a + k2 * b + k3 * a * a + k4 * a * b;
    let kl = 0.3963377774 * a + 0.2158037573 * b;
    let km = -0.1055613458 * a - 0.0638541728 * b;
    let ks = -0.0894841775 * a - 1.2914855480 * b;
    let l_ = 1.0 + sat * kl;
    let m_ = 1.0 + sat * km;
    let s_ = 1.0 + sat * ks;
    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;
    let l_ds = 3.0 * kl * l_ * l_;
    let m_ds = 3.0 * km * m_ * m_;
    let s_ds = 3.0 * ks * s_ * s_;
    let l_ds2 = 6.0 * kl * kl * l_;
    let m_ds2 = 6.0 * km * km * m_;
    let s_ds2 = 6.0 * ks * ks * s_;
    let f = wl * l + wm * m + ws * s;
    let f1 = wl * l_ds + wm * m_ds + ws * s_ds;
    let f2 = wl * l_ds2 + wm * m_ds2 + ws * s_ds2;
    sat - f * f1 / (f1 * f1 - 0.5 * f * f2)
}

fn find_cusp(a: f32, b: f32) -> Lc {
    let sat = compute_max_saturation(a, b);
    let [r, g, b] = oklab_to_linear_srgb(Lab { l: 1.0, a: sat * a, b: sat * b });
    let l = (1.0 / r.max(g).max(b)).cbrt();
    Lc { l, c: l * sat }
}

fn find_gamut_intersection(a: f32, b: f32, l1: f32, c1: f32, l0: f32, cusp: Lc) -> f32 {
    if (l1 - l0) * cusp.c - (cusp.l - l0) * c1 <= 0.0 {
        return cusp.c * l0 / (c1 * cusp.l + cusp.c * (l0 - l1));
    }
    let t = cusp.c * (l0 - 1.0) / (c1 * (cusp.l - 1.0) + cusp.c * (l0 - l1));
    let dl = l1 - l0;
    let dc = c1;
    let kl = 0.3963377774 * a + 0.2158037573 * b;
    let km = -0.1055613458 * a - 0.0638541728 * b;
    let ks = -0.0894841775 * a - 1.2914855480 * b;
    let l_dt = dl + dc * kl;
    let m_dt = dl + dc * km;
    let s_dt = dl + dc * ks;
    let light = l0 * (1.0 - t) + t * l1;
    let chroma = t * c1;
    let l_ = light + chroma * kl;
    let m_ = light + chroma * km;
    let s_ = light + chroma * ks;
    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;
    let ldt = 3.0 * l_dt * l_ * l_;
    let mdt = 3.0 * m_dt * m_ * m_;
    let sdt = 3.0 * s_dt * s_ * s_;
    let ldt2 = 6.0 * l_dt * l_dt * l_;
    let mdt2 = 6.0 * m_dt * m_dt * m_;
    let sdt2 = 6.0 * s_dt * s_dt * s_;
    let r = 4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s - 1.0;
    let r1 = 4.0767416621 * ldt - 3.3077115913 * mdt + 0.2309699292 * sdt;
    let r2 = 4.0767416621 * ldt2 - 3.3077115913 * mdt2 + 0.2309699292 * sdt2;
    let ur = r1 / (r1 * r1 - 0.5 * r * r2);
    let tr = -r * ur;
    let g = -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s - 1.0;
    let g1 = -1.2684380046 * ldt + 2.6097574011 * mdt - 0.3413193965 * sdt;
    let g2 = -1.2684380046 * ldt2 + 2.6097574011 * mdt2 - 0.3413193965 * sdt2;
    let ug = g1 / (g1 * g1 - 0.5 * g * g2);
    let tg = -g * ug;
    let blue = -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s - 1.0;
    let b1 = -0.0041960863 * ldt - 0.7034186147 * mdt + 1.7076147010 * sdt;
    let b2 = -0.0041960863 * ldt2 - 0.7034186147 * mdt2 + 1.7076147010 * sdt2;
    let ub = b1 / (b1 * b1 - 0.5 * blue * b2);
    let tb = -blue * ub;
    let tr = if ur >= 0.0 { tr } else { f32::MAX };
    let tg = if ug >= 0.0 { tg } else { f32::MAX };
    let tb = if ub >= 0.0 { tb } else { f32::MAX };
    t + tr.min(tg.min(tb))
}

const K1: f32 = 0.206;
const K2: f32 = 0.03;
const K3: f32 = (1.0 + K1) / (1.0 + K2);

#[inline]
fn toe(x: f32) -> f32 {
    0.5 * (K3 * x - K1 + ((K3 * x - K1) * (K3 * x - K1) + 4.0 * K2 * K3 * x).sqrt())
}

#[inline]
fn toe_inv(x: f32) -> f32 {
    (x * x + K1 * x) / (K3 * (x + K2))
}

fn to_st(cusp: Lc) -> St {
    St { s: cusp.c / cusp.l, t: cusp.c / (1.0 - cusp.l) }
}

fn get_st_mid(a: f32, b: f32) -> St {
    let s = 0.11516993 + 1.0 / (7.44778970 + 4.15901240 * b
        + a * (-2.19557347 + 1.75198401 * b
            + a * (-2.13704948 - 10.02301043 * b
                + a * (-4.24894561 + 5.38770819 * b + 4.69891013 * a))));
    let t = 0.11239642 + 1.0 / (1.61320320 - 0.68124379 * b
        + a * (0.40370612 + 0.90148123 * b
            + a * (-0.27087943 + 0.61223990 * b
                + a * (0.00299215 - 0.45399568 * b - 0.14661872 * a))));
    St { s, t }
}

fn get_cs(l: f32, a: f32, b: f32) -> Cs {
    let cusp = find_cusp(a, b);
    let c_max = find_gamut_intersection(a, b, l, 1.0, l, cusp);
    let st_max = to_st(cusp);
    let k = c_max / (l * st_max.s).min((1.0 - l) * st_max.t);
    let st_mid = get_st_mid(a, b);
    let ca = l * st_mid.s;
    let cb = (1.0 - l) * st_mid.t;
    let c_mid = 0.9 * k * (1.0 / (1.0 / (ca * ca * ca * ca) + 1.0 / (cb * cb * cb * cb))).sqrt().sqrt();
    let ca = l * 0.4;
    let cb = (1.0 - l) * 0.8;
    let c_0 = (1.0 / (1.0 / (ca * ca) + 1.0 / (cb * cb))).sqrt();
    Cs { c_0, c_mid, c_max }
}

pub fn okhsl_to_srgb(h: f32, s: f32, l: f32) -> Rgb {
    if l == 1.0 { return [1.0; 3]; }
    if l == 0.0 { return [0.0; 3]; }
    let a = (2.0 * PI * h).cos();
    let b = (2.0 * PI * h).sin();
    let l = toe_inv(l);
    let Cs { c_0, c_mid, c_max } = get_cs(l, a, b);
    let mid = 0.8;
    let mid_inv = 1.25;
    let c = if s < mid {
        let t = mid_inv * s;
        let k1 = mid * c_0;
        let k2 = 1.0 - k1 / c_mid;
        t * k1 / (1.0 - k2 * t)
    } else {
        let t = (s - mid) / (1.0 - mid);
        let k0 = c_mid;
        let k1 = (1.0 - mid) * c_mid * c_mid * mid_inv * mid_inv / c_0;
        let k2 = 1.0 - k1 / (c_max - c_mid);
        k0 + t * k1 / (1.0 - k2 * t)
    };
    oklab_to_linear_srgb(Lab { l, a: c * a, b: c * b }).map(srgb_transfer_function)
}

pub fn srgb_to_okhsl(rgb: Rgb) -> [f32; 3] {
    if rgb == [0.0; 3] { return [0.0; 3]; }
    let lab = linear_srgb_to_oklab(rgb.map(srgb_transfer_function_inv));
    let c = (lab.a * lab.a + lab.b * lab.b).sqrt();
    let a = lab.a / c;
    let b = lab.b / c;
    let l = lab.l;
    let h = 0.5 + 0.5 * (-lab.b).atan2(-lab.a) / PI;
    let Cs { c_0, c_mid, c_max } = get_cs(l, a, b);
    let mid = 0.8;
    let mid_inv = 1.25;
    let s = if c < c_mid {
        let k1 = mid * c_0;
        let k2 = 1.0 - k1 / c_mid;
        let t = c / (k1 + k2 * c);
        t * mid
    } else {
        let k0 = c_mid;
        let k1 = (1.0 - mid) * c_mid * c_mid * mid_inv * mid_inv / c_0;
        let k2 = 1.0 - k1 / (c_max - c_mid);
        let t = (c - k0) / (k1 + k2 * (c - k0));
        mid + (1.0 - mid) * t
    };
    [h, s, toe(l)]
}

pub fn okhsv_to_srgb(h: f32, s: f32, v: f32) -> Rgb {
    let a = (2.0 * PI * h).cos();
    let b = (2.0 * PI * h).sin();
    let st_max = to_st(find_cusp(a, b));
    let s0 = 0.5;
    let k = 1.0 - s0 / st_max.s;
    let lv = 1.0 - s * s0 / (s0 + st_max.t - st_max.t * k * s);
    let cv = s * st_max.t * s0 / (s0 + st_max.t - st_max.t * k * s);
    let l = v * lv;
    let c = v * cv;
    let lvt = toe_inv(lv);
    let cvt = cv * lvt / lv;
    let l_new = toe_inv(l);
    // The vendored algorithm performs this division even for L == 0.
    // Preserve its behavior instead of silently changing legacy edge cases.
    let c = c * l_new / l;
    let l = l_new;
    let [rs, gs, bs] = oklab_to_linear_srgb(Lab { l: lvt, a: a * cvt, b: b * cvt });
    let scale_l = (1.0 / rs.max(gs).max(bs.max(0.0))).cbrt();
    let l = l * scale_l;
    let c = c * scale_l;
    oklab_to_linear_srgb(Lab { l, a: c * a, b: c * b }).map(srgb_transfer_function)
}

pub fn srgb_to_okhsv(rgb: Rgb) -> [f32; 3] {
    let lab = linear_srgb_to_oklab(rgb.map(srgb_transfer_function_inv));
    let c = (lab.a * lab.a + lab.b * lab.b).sqrt();
    let a = lab.a / c;
    let b = lab.b / c;
    let l = lab.l;
    let h = 0.5 + 0.5 * (-lab.b).atan2(-lab.a) / PI;
    let st_max = to_st(find_cusp(a, b));
    let s0 = 0.5;
    let k = 1.0 - s0 / st_max.s;
    let t = st_max.t / (c + l * st_max.t);
    let lv = t * l;
    let cv = t * c;
    let lvt = toe_inv(lv);
    let cvt = cv * lvt / lv;
    let [rs, gs, bs] = oklab_to_linear_srgb(Lab { l: lvt, a: a * cvt, b: b * cvt });
    let scale_l = (1.0 / rs.max(gs).max(bs.max(0.0))).cbrt();
    let l = l / scale_l;
    let c = c / scale_l;
    // The reference also computes C * toe(L) / L here, but that value is not
    // used for the returned HSV. It is intentionally not evaluated.
    let _ = c;
    let l = toe(l);
    let v = l / lv;
    let s = (s0 + st_max.t) * cv / (st_max.t * s0 + st_max.t * k * cv);
    [h, s, v]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oklab_red_reference() {
        let lab = linear_srgb_to_oklab([1.0, 0.0, 0.0]);
        assert!((lab.l - 0.6279554).abs() < 0.000002);
        assert!((lab.a - 0.2248631).abs() < 0.000002);
        assert!((lab.b - 0.1258463).abs() < 0.000002);
        let rgb = oklab_to_linear_srgb(lab);
        for (x, y) in rgb.into_iter().zip([1.0, 0.0, 0.0]) { assert!((x - y).abs() < 0.000002); }
    }

    #[test]
    fn hsl_roundtrip() {
        for rgb in [[0.8, 0.2, 0.1], [0.15, 0.6, 0.35], [0.3, 0.4, 0.8]] {
            let [h,s,l] = srgb_to_okhsl(rgb);
            let result = okhsl_to_srgb(h,s,l);
            for (x,y) in result.into_iter().zip(rgb) { assert!((x-y).abs() < 0.0005); }
        }
        assert_eq!(okhsl_to_srgb(0.3,0.9,0.0), [0.0;3]);
        assert_eq!(okhsl_to_srgb(0.3,0.9,1.0), [1.0;3]);
    }

    #[test]
    fn hsv_roundtrip() {
        let [h,s,v] = srgb_to_okhsv([0.3,0.6,0.8]);
        for (x,y) in okhsv_to_srgb(h,s,v).into_iter().zip([0.3,0.6,0.8]) { assert!((x-y).abs() < 0.0005); }
    }
}
