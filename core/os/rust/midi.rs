//**************************************************************************
//  midi.rs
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

#[repr(i32)]
#[derive(PartialEq)]
enum Category {
    Data,
    Voice,
    SysExBegin,
    SystemCommon,
    SysExEnd,
    RealTime,
}

#[no_mangle]
extern "C" fn godot_midi_category(byte: u8) -> Category {
    match byte {
        0..=0x7f => Category::Data,
        0x80..=0xef => Category::Voice,
        0xf0 => Category::SysExBegin,
        0xf7 => Category::SysExEnd,
        0xf8..=0xff => Category::RealTime,
        _ => Category::SystemCommon,
    }
}

#[no_mangle]
extern "C" fn godot_midi_message(status: u8) -> u8 {
    match status {
        0..=0x7f => 0,
        0x80..=0xef => status >> 4,
        _ => status,
    }
}

#[no_mangle]
extern "C" fn godot_midi_data_length(message: i32) -> usize {
    match message {
        8..=11 | 14 | 0xf2 => 2,
        12 | 13 | 0xf1 | 0xf3 => 1,
        _ => 0,
    }
}

#[repr(C)]
#[derive(Default)]
struct Parser {
    status: u8,
    received: u8,
    data: [u8; 2],
}

// Returns the completed status byte, or zero if more input is needed.
// Real-time bytes leave pending data and running status intact.
#[no_mangle]
extern "C" fn godot_midi_parse(parser: &mut Parser, byte: u8) -> u8 {
    match godot_midi_category(byte) {
        Category::RealTime => byte,
        Category::SysExBegin | Category::SysExEnd => {
            *parser = Parser::default();
            0
        }
        Category::Voice | Category::SystemCommon => {
            parser.received = 0;
            if godot_midi_data_length(i32::from(godot_midi_message(byte))) == 0 {
                parser.status = 0;
                return byte;
            }
            parser.status = byte;
            0
        }
        Category::Data => {
            let required = godot_midi_data_length(i32::from(godot_midi_message(parser.status)));
            let i = usize::from(parser.received);
            if i >= required {
                return 0;
            }
            parser.data[i] = byte;
            parser.received += 1;
            if usize::from(parser.received) < required {
                return 0;
            }
            parser.received = 0;
            let status = parser.status;
            if status >= 0xf0 {
                parser.status = 0;
            }
            status
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interleaved_and_running_status() {
        let mut parser = Parser::default();
        let messages: Vec<_> = [0x92, 60, 0xf8, 64, 61, 65, 0xf0, 1, 2, 0xf7, 3, 0xf3, 4, 5]
            .into_iter()
            .map(|b| godot_midi_parse(&mut parser, b))
            .filter(|s| *s != 0)
            .collect();
        assert_eq!(messages, [0xf8, 0x92, 0x92, 0xf3]);
    }
}
