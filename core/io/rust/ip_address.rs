//**************************************************************************
//  ip_address.rs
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
use std::io::Write;
use std::net::{Ipv4Addr, Ipv6Addr};

// Godot accepts zero-padded decimal octets, unlike std::net's IPv4 parser.
fn ipv4(text: &str) -> Option<Ipv4Addr> {
    let mut octets = [0; 4];
    let mut parts = text.split('.');
    for octet in &mut octets {
        let part = parts.next()?;
        if !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *octet = part.parse().ok()?;
    }
    parts.next().is_none().then(|| Ipv4Addr::from(octets))
}

fn parse(chars: &[u32]) -> Option<Ipv6Addr> {
    let mut buf = [0; 39];
    let bytes = buf.get_mut(..chars.len())?;
    for (dst, &c) in bytes.iter_mut().zip(chars) {
        *dst = u8::try_from(c).ok()?;
    }
    let text = std::str::from_utf8(bytes).ok()?;
    if !text.contains(':') {
        return (text.len() < 16)
            .then(|| ipv4(text))?
            .map(|ip| ip.to_ipv6_mapped());
    }
    if text.contains('.') {
        // Only IPv4-mapped addresses may have a dotted suffix.
        let (prefix, suffix) = text.rsplit_once(':')?;
        let ip = ipv4(suffix)?;
        let (zeros, marker) = prefix.rsplit_once(':')?;
        if !marker.eq_ignore_ascii_case("ffff") {
            return None;
        }
        let mapped = format!("{zeros}:ffff:0:0").parse::<Ipv6Addr>().ok()?;
        mapped.to_ipv4_mapped()?;
        return Some(ip.to_ipv6_mapped());
    }
    text.parse().ok()
}

#[no_mangle]
unsafe extern "C" fn rd_io_ip_parse(text: *const u32, len: usize, out: *mut [u8; 16]) -> bool {
    let Some(ip) = parse(unsafe { input(text, len) }) else {
        return false;
    };
    unsafe { out.write(ip.octets()) };
    true
}

#[no_mangle]
unsafe extern "C" fn rd_io_ip_format(address: *const [u8; 16], out: *mut [u8; 40]) {
    let ip = Ipv6Addr::from(unsafe { *address });
    let mut text = [0; 40];
    let mut dst = text.as_mut_slice();
    if let Some(v4) = ip.to_ipv4_mapped() {
        let _ = write!(dst, "{v4}");
    } else {
        // Engine strings always include all eight groups.
        for (i, part) in ip.segments().iter().enumerate() {
            if i > 0 {
                let _ = dst.write_all(b":");
            }
            let _ = write!(dst, "{part:x}");
        }
    }
    unsafe { out.write(text) };
}

#[test]
fn mapped_addresses() {
    let read = |s: &str| parse(&s.bytes().map(u32::from).collect::<Vec<_>>());
    assert_eq!(read("::FFFF:127.0.0.1"), read("127.00.0.1"));
    assert_eq!(read("::1"), Some(Ipv6Addr::LOCALHOST));
    for bad in [
        "::127.0.0.1",
        "1::ffff:127.0.0.1",
        "::ffff:256.0.0.1",
        "::1::",
        "1.2.+3.4",
    ] {
        assert_eq!(read(bad), None);
    }
}
