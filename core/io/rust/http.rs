//**************************************************************************
//  http.rs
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

use super::input;
use std::ffi::c_void;

fn trim(mut s: &[u32]) -> &[u32] {
    while matches!(s.first(), Some(0..=32)) {
        s = &s[1..];
    }
    while matches!(s.last(), Some(0..=32)) {
        s = &s[..s.len() - 1];
    }
    s
}

#[no_mangle]
unsafe extern "C" fn rd_io_http_header(data: *const u32, len: usize) -> i32 {
    let line = trim(unsafe { input(data, len) });
    if line.is_empty() {
        return -1;
    }
    line.iter().position(|&c| c == b':' as u32).unwrap_or(0) as i32
}

#[no_mangle]
unsafe extern "C" fn rd_io_http_chunk(data: *const u8, len: usize) -> i32 {
    let mut size = 0;
    for &byte in unsafe { input(data, len) } {
        let Some(digit) = char::from(byte).to_digit(16) else {
            return -1;
        };
        size = (size << 4) | digit;
        if size > 1 << 24 {
            return -2;
        }
    }
    size as i32
}

#[repr(C)]
struct Response {
    size: i64,
    status: i32,
    chunked: bool,
    until_eof: bool,
}

fn starts(s: &[u32], prefix: &[u8]) -> bool {
    s.len() >= prefix.len()
        && s.iter()
            .zip(prefix)
            .all(|(&a, &b)| a < 128 && (a as u8).eq_ignore_ascii_case(&b))
}

fn number(s: &[u32]) -> i64 {
    crate::string::integer(s, true, &mut false)
}

fn parse(text: &[u32], head: bool, mut emit: impl FnMut(&[u32])) -> Response {
    let mut result = Response {
        size: -1,
        status: 200,
        chunked: false,
        until_eof: false,
    };
    let mut close = false;
    for (i, line) in text.split(|&c| c == 10).enumerate() {
        let header = trim(line);
        if header.is_empty() {
            continue;
        }
        if i == 0 && line.starts_with(&[72, 84, 84, 80]) {
            result.status = number(line.split(|&c| c == 32).nth(1).unwrap_or_default()) as i32;
            continue;
        }
        if starts(header, b"content-length:") {
            result.size = number(&header[b"content-length:".len()..]);
        } else if starts(header, b"transfer-encoding:") {
            let value = trim(&header[b"transfer-encoding:".len()..]);
            result.chunked |= value
                .iter()
                .copied()
                .eq(b"chunked".iter().copied().map(u32::from));
        } else if starts(header, b"connection: close") {
            close = true;
        }
        emit(header);
    }
    if head {
        result.size = 0;
    }
    result.until_eof = close && result.size == -1 && !result.chunked;
    result
}

#[no_mangle]
unsafe extern "C" fn rd_io_http_response(
    text: *const u32,
    len: usize,
    head: bool,
    emit: extern "C" fn(*mut c_void, *const u32, usize),
    ctx: *mut c_void,
    out: *mut Response,
) {
    let response = parse(unsafe { input(text, len) }, head, |line| {
        emit(ctx, line.as_ptr(), line.len())
    });
    unsafe { out.write(response) };
}

#[test]
fn response_framing() {
    let parse_headers =
        |s: &str, head| parse(&s.bytes().map(u32::from).collect::<Vec<_>>(), head, |_| {});
    let r = parse_headers(
        "HTTP/1.1 206 Partial\r\nCoNTent-Length: 123\r\nConnection: close\r\n",
        false,
    );
    assert_eq!((r.status, r.size, r.until_eof), (206, 123, false));
    assert!(parse_headers("Connection: close\n", false).until_eof);
    assert_eq!(parse_headers("Content-Length: 42\n", true).size, 0);
    assert!(parse_headers("Transfer-Encoding: chunked\n", false).chunked);
    for (s, n) in [
        ("fA", 250),
        ("1000000", 1 << 24),
        ("1000001", -2),
        ("1g", -1),
    ] {
        assert_eq!(unsafe { rd_io_http_chunk(s.as_ptr(), s.len()) }, n);
    }
}
