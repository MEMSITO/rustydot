//**************************************************************************
//  image.rs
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

// Image::Format order is checked at the bridge. Each entry contains bytes
// per pixel before block compression. Compressed formats use a base of one.
const PIXEL_BYTES: [u8; 49] = [
    1, 2, 1, 2, 3, 4, 2, 2, // L8 through RGB565
    4, 8, 12, 16, 2, 4, 6, 8, 4, // RF through RGBE9995
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, // DXT1 through ASTC 8x8 HDR
    2, 4, 6, 8, 2, 4, 6, 8, // 16-bit integer channels
    1, 1, // ASTC 6x6
];

#[no_mangle]
extern "C" fn rd_io_pixel_size(format: i32) -> i32 {
    PIXEL_BYTES
        .get(format as usize)
        .copied()
        .unwrap_or(0)
        .into()
}

#[no_mangle]
extern "C" fn rd_io_block_size(format: i32) -> i32 {
    match format {
        17..=36 => 4,
        37 | 38 => 8,
        47 | 48 => 6,
        _ => 1,
    }
}

#[no_mangle]
extern "C" fn rd_io_shift_pixels(format: i32, pixels: u64) -> u64 {
    match format {
        17 | 20 | 25 | 26 | 27 | 30 | 32 => pixels >> 1,
        37 | 38 => pixels >> 2,
        47 | 48 => pixels.wrapping_mul(4) / 9,
        _ => pixels,
    }
}

#[repr(C)]
#[derive(Debug, PartialEq)]
struct Layout {
    bytes: i64,
    width: i32,
    height: i32,
    levels: i32,
}

fn layout(width: i32, height: i32, format: i32, levels: i64, physical: bool) -> Layout {
    let block = rd_io_block_size(format);
    let unit = rd_io_pixel_size(format) as u64;
    let padded = |d: i32| (d.max(0) as u64).div_ceil(block as u64) * block as u64;
    // Instance offsets report physical block dimensions. Static size queries
    // continue down to a single logical texel even in block-compressed images.
    let min = if physical { block } else { 1 };
    let mut out = Layout {
        bytes: 0,
        width,
        height,
        levels: 0,
    };
    let mut remaining = levels;
    while remaining != 0 {
        let pixels = padded(out.width) * padded(out.height);
        let size =
            rd_io_shift_pixels(format, pixels.saturating_mul(unit)).min(i64::MAX as u64) as i64;
        if out.width == min && out.height == min {
            // A negative level count requests the entire chain, including 1x1.
            out.bytes = out
                .bytes
                .saturating_add(size.saturating_mul(remaining.max(1)));
            if remaining > 0 {
                out.levels = (levels - 1) as i32;
            }
            break;
        }
        out.bytes = out.bytes.saturating_add(size);
        out.width = min.max(out.width >> 1);
        out.height = min.max(out.height >> 1);
        if remaining > 0 {
            remaining -= 1;
        }
        if remaining != 0 {
            out.levels += 1;
        }
    }
    out
}

#[no_mangle]
unsafe extern "C" fn rd_io_image_layout(
    w: i32,
    h: i32,
    format: i32,
    levels: i64,
    physical: bool,
    out: *mut Layout,
) {
    unsafe { out.write(layout(w, h, format, levels, physical)) };
}

fn convert_bytes(src: &[u8], dst: &mut [u8], from: i32, to: i32) {
    let n = rd_io_pixel_size(from) as usize;
    let m = rd_io_pixel_size(to) as usize;
    for (s, d) in src.chunks_exact(n).zip(dst.chunks_exact_mut(m)) {
        let [r, g, b, a] = match from {
            0 => [s[0], s[0], s[0], 255],
            1 => [s[0], s[0], s[0], s[1]],
            2 => [s[0], 0, 0, 255],
            3 => [s[0], s[1], 0, 255],
            4 => [s[0], s[1], s[2], 255],
            _ => [s[0], s[1], s[2], s[3]],
        };
        if to <= 1 {
            // Rec. 709 with the engine's fixed-point rounding.
            d[0] = ((13938 * u32::from(r) + 46869 * u32::from(g) + 4729 * u32::from(b) + 32768)
                >> 16) as u8;
            if to == 1 {
                d[1] = a;
            }
        } else {
            d.copy_from_slice(&[r, g, b, a][..m]);
        }
    }
}

fn convert(src: &[u8], dst: &mut [u8], from: i32, to: i32) -> bool {
    let n = rd_io_pixel_size(from) as usize;
    let m = rd_io_pixel_size(to) as usize;
    if n == 0
        || m == 0
        || !src.len().is_multiple_of(n)
        || (src.len() / n).checked_mul(m) != Some(dst.len())
    {
        return false;
    }
    match (from, to) {
        (0..=5, 0..=5) => convert_bytes(src, dst, from, to),
        (8..=11, 8..=11) | (12..=15, 12..=15) => {
            // Keep float/half representations (including NaN payloads) intact.
            let one = 1f32.to_ne_bytes();
            let half_one = 0x3c00u16.to_ne_bytes();
            let alpha: &[u8] = if from <= 11 { &one } else { &half_one };
            for (s, d) in src.chunks_exact(n).zip(dst.chunks_exact_mut(m)) {
                let common = n.min(m);
                d[..common].copy_from_slice(&s[..common]);
                d[common..].fill(0);
                if m > n && m == 4 * alpha.len() {
                    d[m - alpha.len()..].copy_from_slice(alpha);
                }
            }
        }
        _ => return false,
    }
    true
}

#[no_mangle]
unsafe extern "C" fn rd_io_image_convert(
    src: *const u8,
    src_len: usize,
    from: i32,
    dst: *mut u8,
    dst_len: usize,
    to: i32,
) -> bool {
    if src.is_null()
        || dst.is_null()
        || src_len > isize::MAX as usize
        || dst_len > isize::MAX as usize
    {
        return false;
    }
    let src = unsafe { std::slice::from_raw_parts(src, src_len) };
    let dst = unsafe { std::slice::from_raw_parts_mut(dst, dst_len) };
    convert(src, dst, from, to)
}

#[repr(i32)]
#[derive(Clone, Copy)]
#[allow(dead_code)] // Constructed by the engine through the C ABI.
enum Transform {
    Clockwise,
    Counterclockwise,
    Half,
    FlipX,
    FlipY,
}

fn reverse(data: &mut [u8], step: usize) {
    for i in 0..data.len() / step / 2 {
        let (left, right) = data.split_at_mut(data.len() - (i + 1) * step);
        left[i * step..(i + 1) * step].swap_with_slice(&mut right[..step]);
    }
}

fn transform(data: &mut [u8], w: usize, h: usize, pixel: usize, op: Transform) {
    match op {
        Transform::Half => reverse(data, pixel),
        Transform::FlipX => {
            for row in data.chunks_exact_mut(w * pixel) {
                reverse(row, pixel);
            }
        }
        Transform::FlipY => reverse(data, w * pixel),
        Transform::Clockwise | Transform::Counterclockwise => {
            // Rotate in place by applying each permutation cycle backwards.
            let previous = |i: usize| match op {
                Transform::Clockwise => (h - 1 - i % h) * w + i / h,
                _ => (i % h) * w + (w - 1 - i / h),
            };
            let mut tmp = [0; 16];
            let mut cycle = |first: usize| {
                let mut current = first;
                tmp[..pixel].copy_from_slice(&data[first * pixel..(first + 1) * pixel]);
                let mut count = 1;
                loop {
                    let prev = previous(current);
                    if prev == first {
                        break;
                    }
                    data.copy_within(prev * pixel..(prev + 1) * pixel, current * pixel);
                    current = prev;
                    count += 1;
                }
                data[current * pixel..(current + 1) * pixel].copy_from_slice(&tmp[..pixel]);
                count
            };
            if w == h {
                for y in 0..h / 2 {
                    for x in 0..w.div_ceil(2) {
                        cycle(y * w + x);
                    }
                }
            } else {
                let mut remaining = w * h;
                for first in 0..w * h {
                    // Only the smallest index of each cycle performs the move.
                    let mut prev = previous(first);
                    while prev > first {
                        prev = previous(prev);
                    }
                    if prev == first {
                        remaining -= cycle(first);
                    }
                    if remaining == 0 {
                        break;
                    }
                }
            }
        }
    }
}

#[repr(C)]
struct Image {
    data: *mut u8,
    len: usize,
    width: usize,
    height: usize,
}

impl Image {
    fn byte_len(&self, pixel: usize) -> Option<usize> {
        let len = self.width.checked_mul(self.height)?.checked_mul(pixel)?;
        (len <= self.len && len <= isize::MAX as usize && (len == 0 || !self.data.is_null()))
            .then_some(len)
    }
}

#[no_mangle]
unsafe extern "C" fn rd_io_image_transform(image: &Image, pixel: usize, op: Transform) -> bool {
    if !(1..=16).contains(&pixel) {
        return false;
    }
    let Some(len) = image.byte_len(pixel) else {
        return false;
    };
    if len > 0 {
        let data = unsafe { std::slice::from_raw_parts_mut(image.data, len) };
        transform(data, image.width, image.height, pixel, op);
    }
    true
}

#[no_mangle]
unsafe extern "C" fn rd_io_image_copy(
    src: &Image,
    dst: &Image,
    pixel: usize,
    x: usize,
    y: usize,
    nearest: bool,
) -> bool {
    if !(1..=16).contains(&pixel) {
        return false;
    }
    let Some(src_len) = src.byte_len(pixel) else {
        return false;
    };
    let Some(dst_len) = dst.byte_len(pixel) else {
        return false;
    };
    if dst_len == 0 || (nearest && src_len == 0) {
        return false;
    }
    let source = unsafe { super::input(src.data, src_len) };
    let output = unsafe { std::slice::from_raw_parts_mut(dst.data, dst_len) };
    if nearest {
        let sample =
            |p: usize, s: usize, d: usize| ((p as f64 + 0.5) * s as f64 / d as f64) as usize;
        for (row, line) in output.chunks_exact_mut(dst.width * pixel).enumerate() {
            let start = sample(row, src.height, dst.height) * src.width;
            for (col, p) in line.chunks_exact_mut(pixel).enumerate() {
                let offset = (start + sample(col, src.width, dst.width)) * pixel;
                p.copy_from_slice(&source[offset..offset + pixel]);
            }
        }
    } else {
        // Image::initialize_data zeroes pixels outside the source rectangle.
        let bytes = src.width.saturating_sub(x).min(dst.width) * pixel;
        if bytes == 0 {
            return true;
        }
        for row in 0..src.height.saturating_sub(y).min(dst.height) {
            let start = ((y + row) * src.width + x) * pixel;
            let offset = row * dst.width * pixel;
            output[offset..offset + bytes].copy_from_slice(&source[start..start + bytes]);
        }
    }
    true
}

#[test]
fn block_layouts() {
    assert_eq!(
        layout(7, 5, 5, -1, false),
        Layout {
            bytes: 168,
            width: 1,
            height: 1,
            levels: 2
        }
    );
    assert_eq!(layout(7, 5, 17, -1, false).bytes, 48);
    assert_eq!(
        layout(7, 5, 17, 1, true),
        Layout {
            bytes: 32,
            width: 4,
            height: 4,
            levels: 0
        }
    );
    assert_eq!(layout(7, 5, 47, 1, false).bytes, 32);
    assert_eq!(layout(7, 5, 37, 1, false).bytes, 16);
}

#[test]
fn pixel_formats() {
    let mut result = [0; 8];
    assert!(convert(&[10, 20, 30, 40], &mut result, 1, 5));
    assert_eq!(result, [10, 10, 10, 20, 30, 30, 30, 40]);
    assert!(convert(&[255, 0, 0, 20], &mut result[..2], 5, 1));
    assert_eq!(result[..2], [54, 20]);
    assert!(convert(&[1, 2], &mut result, 12, 15));
    assert_eq!(result[6..], 0x3c00u16.to_ne_bytes());
}

#[test]
fn rotations() {
    for w in 1..=10 {
        for h in 1..=10 {
            let mut data = (0..w * h * 3).map(|x| x as u8).collect::<Vec<_>>();
            let original = data.clone();
            transform(&mut data, w, h, 3, Transform::Clockwise);
            for y in 0..h {
                for x in 0..w {
                    assert_eq!(data[(x * h + h - 1 - y) * 3], original[(y * w + x) * 3]);
                }
            }
            transform(&mut data, h, w, 3, Transform::Counterclockwise);
            assert_eq!(original, data);
            transform(&mut data, w, h, 3, Transform::Half);
            transform(&mut data, w, h, 3, Transform::FlipX);
            transform(&mut data, w, h, 3, Transform::FlipY);
            assert_eq!(original, data);
        }
    }
}
