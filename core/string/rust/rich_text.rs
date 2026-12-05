//**************************************************************************
//  rich_text.rs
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

use super::{input, write_output, Output};
use std::ffi::c_void;

type Color = extern "C" fn(*const u32, usize, *mut i32);

fn ascii(out: &mut Vec<u32>, s: &str) {
    out.extend(s.bytes().map(u32::from));
}

fn ansi_color(name: &str, tag: &str, raw: &[u32], color: Color) -> String {
    let (fg, bg) = match name {
        "black" => ("30", "40"),
        "red" => ("91", "101"),
        "green" | "lime" => ("92", "102"),
        "yellow" => ("93", "103"),
        "blue" => ("94", "104"),
        "magenta" => ("95", "105"),
        "cyan" => ("96", "106"),
        "white" => ("97", "107"),
        "gray" => ("90", "100"),
        "pink" => ("38;5;218", "48;5;218"),
        "purple" => ("38;5;98", "48;5;98"),
        "orange" => ("38;5;208", "48;5;208"),
        _ => {
            let mut rgb = [0; 3];
            color(raw.as_ptr(), raw.len(), rgb.as_mut_ptr());
            let [r, g, b] = rgb;
            let rgb = format!("{r};{g};{b}");
            return match tag {
                "color" => format!("\x1b[38;2;{rgb}m"),
                "bgcolor" => format!("\x1b[48;2;{rgb}m"),
                _ => format!("\x1b[38;2;{rgb};48;2;{rgb}m"),
            };
        }
    };
    match tag {
        "color" => format!("\x1b[{fg}m"),
        "bgcolor" => format!("\x1b[{bg}m"),
        _ => format!("\x1b[{fg};{bg}m"),
    }
}

#[no_mangle]
pub unsafe extern "C" fn rd_string_rich_text(
    src: *const u32,
    len: usize,
    color: Color,
    out: Output,
    ctx: *mut c_void,
) {
    let mut rest = input(src, len);
    let mut output = Vec::with_capacity(len);
    let mut link = false;
    while let Some(open) = rest.iter().position(|&c| c == b'[' as u32) {
        output.extend_from_slice(&rest[..open]);
        rest = &rest[open..];
        let Some(close) = rest.iter().position(|&c| c == b']' as u32) else {
            break;
        };
        let raw = &rest[1..close];
        let tag: String = raw
            .iter()
            .map(|&c| char::from_u32(c).unwrap_or(char::REPLACEMENT_CHARACTER))
            .collect();
        let ansi = match tag.as_str() {
            "b" => "\x1b[1m",
            "/b" | "/code" => "\x1b[22m",
            "i" => "\x1b[3m",
            "/i" => "\x1b[23m",
            "u" => "\x1b[4m",
            "/u" => "\x1b[24m",
            "s" => "\x1b[9m",
            "/s" => "\x1b[29m",
            "indent" => "    ",
            "code" => "\x1b[2m",
            "center" => "\n\t\t\t",
            "right" => "\n\t\t\t\t\t\t",
            "/indent" | "url" | "/center" | "/right" => "",
            "/url" if link => {
                link = false;
                "\x1b]8;;\x1b\\"
            }
            "/url" => "",
            "/color" => "\x1b[39m",
            "/bgcolor" => "\x1b[49m",
            "/fgcolor" => "\x1b[39;49m",
            _ if tag.starts_with("url=") => {
                link = true;
                ascii(&mut output, "\x1b]8;;");
                output.extend_from_slice(&raw[4..]);
                "\x1b\\"
            }
            _ => {
                if let Some((kind, name)) = tag
                    .split_once('=')
                    .filter(|(kind, _)| matches!(*kind, "color" | "bgcolor" | "fgcolor"))
                {
                    ascii(
                        &mut output,
                        &ansi_color(name, kind, &raw[kind.len() + 1..], color),
                    );
                } else {
                    output.push(b'[' as u32);
                    rest = &rest[1..];
                    continue;
                }
                ""
            }
        };
        ascii(&mut output, ansi);
        rest = &rest[close + 1..];
    }
    output.extend_from_slice(rest);
    ascii(&mut output, "\x1b[0m");
    write_output(out, ctx, &output);
}
