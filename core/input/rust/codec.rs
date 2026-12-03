//**************************************************************************
//  codec.rs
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

use std::slice;

const KEY: i32 = 0;
const MOUSE_BUTTON: i32 = 1;
const MOUSE_MOTION: i32 = 2;
const JOY_MOTION: i32 = 3;
const JOY_BUTTON: i32 = 4;
const MAGNIFY: i32 = 7;
const PAN: i32 = 8;

#[repr(C)]
#[derive(Default, Debug, PartialEq)]
struct WireEvent {
    kind: i32,
    device: i32,
    logical: u32,
    physical: u32,
    label: u32,
    unicode: u32,
    position: [f32; 2],
    tilt: [f32; 2],
    relative: [f32; 2],
    value: f32,
    index: u8,
    mask: u8,
    location: u8,
    shift: bool,
    ctrl: bool,
    alt: bool,
    meta: bool,
    echo: bool,
    pressed: bool,
    double_click: bool,
    pen_inverted: bool,
}

#[no_mangle]
extern "C" fn godot_input_packet_size(kind: i32) -> usize {
    match kind {
        KEY => 19,
        MOUSE_BUTTON => 12,
        MOUSE_MOTION => 31,
        JOY_MOTION => 14,
        JOY_BUTTON => 11,
        MAGNIFY => 14,
        PAN => 18,
        _ => 0,
    }
}

impl WireEvent {
    fn flags(&self) -> u8 {
        let flags = [
            self.shift,
            self.ctrl,
            self.alt,
            self.meta,
            self.echo,
            self.pressed,
            self.double_click,
            self.pen_inverted,
        ];
        flags
            .into_iter()
            .enumerate()
            .fold(0, |bits, (i, flag)| bits | (u8::from(flag) << i))
    }
}

fn put_point(out: &mut [u8], point: [f32; 2]) {
    out[..4].copy_from_slice(&point[0].to_le_bytes());
    out[4..8].copy_from_slice(&point[1].to_le_bytes());
}

fn bytes<const N: usize>(data: &[u8], offset: usize) -> [u8; N] {
    // Packet length was checked once for the complete event.
    data[offset..offset + N].try_into().unwrap()
}

fn point(data: &[u8], offset: usize) -> [f32; 2] {
    [
        f32::from_le_bytes(bytes(data, offset)),
        f32::from_le_bytes(bytes(data, offset + 4)),
    ]
}

fn encode(event: &WireEvent, data: &mut [u8]) {
    data[0] = event.kind as u8;
    if event.kind != JOY_MOTION {
        data[1] = event.flags();
    }
    match event.kind {
        KEY => {
            for (chunk, value) in data[2..18].chunks_exact_mut(4).zip([
                event.logical,
                event.physical,
                event.label,
                event.unicode,
            ]) {
                chunk.copy_from_slice(&value.to_le_bytes());
            }
            data[18] = event.location;
        }
        MOUSE_BUTTON => {
            data[2] = event.index;
            put_point(&mut data[3..11], event.position);
            data[11] = event.mask;
        }
        MOUSE_MOTION => {
            put_point(&mut data[2..10], event.position);
            data[10..14].copy_from_slice(&event.value.to_le_bytes());
            put_point(&mut data[14..22], event.tilt);
            put_point(&mut data[22..30], event.relative);
            data[30] = event.mask;
        }
        JOY_BUTTON => {
            data[2..10].copy_from_slice(&i64::from(event.device).to_le_bytes());
            data[10] = event.index;
        }
        JOY_MOTION => {
            data[1..9].copy_from_slice(&i64::from(event.device).to_le_bytes());
            data[9] = event.index;
            data[10..14].copy_from_slice(&event.value.to_le_bytes());
        }
        PAN => {
            put_point(&mut data[2..10], event.position);
            put_point(&mut data[10..18], event.relative);
        }
        MAGNIFY => {
            put_point(&mut data[2..10], event.position);
            data[10..14].copy_from_slice(&event.value.to_le_bytes());
        }
        _ => unreachable!(),
    }
}

fn decode(data: &[u8]) -> Option<WireEvent> {
    let kind = i32::from(*data.first()?);
    let size = godot_input_packet_size(kind);
    if size == 0 || data.len() < size {
        return None;
    }
    let flags = if kind == JOY_MOTION { 0 } else { data[1] };
    let mut event = WireEvent {
        kind,
        shift: flags & 1 != 0,
        ctrl: flags & 2 != 0,
        alt: flags & 4 != 0,
        meta: flags & 8 != 0,
        echo: flags & 16 != 0,
        pressed: flags & 32 != 0,
        double_click: flags & 64 != 0,
        pen_inverted: flags & 128 != 0,
        ..Default::default()
    };
    match kind {
        KEY => {
            event.logical = u32::from_le_bytes(bytes(data, 2));
            event.physical = u32::from_le_bytes(bytes(data, 6));
            event.label = u32::from_le_bytes(bytes(data, 10));
            event.unicode = u32::from_le_bytes(bytes(data, 14));
            event.location = data[18];
        }
        MOUSE_BUTTON => {
            event.index = data[2];
            event.position = point(data, 3);
            event.mask = data[11];
        }
        MOUSE_MOTION => {
            event.position = point(data, 2);
            event.value = f32::from_le_bytes(bytes(data, 10));
            event.tilt = point(data, 14);
            event.relative = point(data, 22);
            event.mask = data[30];
        }
        JOY_BUTTON => {
            event.device = i64::from_le_bytes(bytes(data, 2)) as i32;
            event.index = data[10];
        }
        JOY_MOTION => {
            event.device = i64::from_le_bytes(bytes(data, 1)) as i32;
            event.index = data[9];
            event.value = f32::from_le_bytes(bytes(data, 10));
        }
        PAN => {
            event.position = point(data, 2);
            event.relative = point(data, 10);
        }
        MAGNIFY => {
            event.position = point(data, 2);
            event.value = f32::from_le_bytes(bytes(data, 10));
        }
        _ => return None,
    }
    Some(event)
}

#[no_mangle]
unsafe extern "C" fn godot_input_encode(event: &WireEvent, ptr: *mut u8, len: usize) -> bool {
    let size = godot_input_packet_size(event.kind);
    if size == 0 || size > len || ptr.is_null() {
        return false;
    }
    encode(event, slice::from_raw_parts_mut(ptr, size));
    true
}

#[no_mangle]
unsafe extern "C" fn godot_input_decode(ptr: *const u8, len: usize, out: *mut WireEvent) -> bool {
    if ptr.is_null() || len == 0 {
        return false;
    }
    if let Some(event) = decode(slice::from_raw_parts(ptr, len)) {
        out.write(event);
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn existing_wire_formats_and_truncated_packets() {
        let packets: &[&[u8]] = &[
            &[
                0, 63, 65, 0, 0, 0, 66, 0, 0, 0, 97, 0, 0, 0, 0xe9, 0, 0, 0, 2,
            ],
            &[1, 97, 3, 0, 0, 128, 63, 0, 0, 0, 192, 4],
            &[
                2, 128, 0, 0, 128, 63, 0, 0, 0, 192, 0, 0, 0, 63, 0, 0, 128, 62, 0, 0, 0, 63, 0, 0,
                64, 64, 0, 0, 128, 64, 1,
            ],
            &[
                3, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 2, 0, 0, 64, 191,
            ],
            &[4, 32, 3, 0, 0, 0, 0, 0, 0, 0, 11],
            &[7, 1, 0, 0, 128, 63, 0, 0, 0, 192, 0, 0, 0, 63],
            &[
                8, 4, 0, 0, 128, 63, 0, 0, 0, 192, 0, 0, 64, 64, 0, 0, 128, 64,
            ],
        ];
        for &packet in packets {
            let event = decode(packet).unwrap();
            let mut encoded = vec![0; godot_input_packet_size(event.kind)];
            encode(&event, &mut encoded);
            assert_eq!(encoded, packet);
            for n in 0..packet.len() {
                assert!(decode(&packet[..n]).is_none());
            }
        }
        let motion = decode(packets[2]).unwrap();
        assert!(motion.pen_inverted);
        assert_eq!(
            (motion.position, motion.value, motion.tilt, motion.relative),
            ([1.0, -2.0], 0.5, [0.25, 0.5], [3.0, 4.0])
        );
        assert_eq!(decode(packets[3]).unwrap().device, -1);
        assert!(decode(&[255; 31]).is_none());
    }
}
