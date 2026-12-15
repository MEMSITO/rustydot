//**************************************************************************
//  path.rs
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

fn starts(path: &[u32], prefix: &[u8]) -> bool {
    path.iter()
        .take(prefix.len())
        .copied()
        .eq(prefix.iter().copied().map(u32::from))
}

// FileAccess and DirAccess share their first three access types.
// UID lookup and pipes are only supported by FileAccess.
fn access(path: &[u32], file: bool) -> i32 {
    if starts(path, b"res://") || (file && starts(path, b"uid://")) {
        0
    } else if starts(path, b"user://") {
        1
    } else if file && starts(path, b"pipe://") {
        3
    } else {
        2
    }
}

#[no_mangle]
unsafe extern "C" fn rd_io_path_access(text: *const u32, len: usize, file: bool) -> i32 {
    access(unsafe { input(text, len) }, file)
}

fn root(path: &[u32]) -> Option<usize> {
    const SLASH: u32 = b'/' as u32;
    match access(path, false) {
        0 => Some(6),
        1 => Some(7),
        _ if path.starts_with(&[SLASH, SLASH]) => {
            // Keep both the server and share components of UNC paths.
            path.iter()
                .enumerate()
                .skip(2)
                .filter(|(_, c)| **c == SLASH)
                .nth(1)
                .map(|(i, _)| i + 1)
        }
        _ if path.first() == Some(&SLASH) => Some(1),
        _ => path
            .windows(2)
            .position(|p| p == [b':' as u32, SLASH])
            .map(|i| i + 2),
    }
}

#[no_mangle]
unsafe extern "C" fn rd_io_path_root(text: *const u32, len: usize) -> usize {
    root(unsafe { input(text, len) }).unwrap_or_default()
}

#[test]
fn access_roots() {
    let text = |s: &str| s.chars().map(u32::from).collect::<Vec<_>>();
    for (s, len) in [
        ("res://a", 6),
        ("user://a", 7),
        ("//host/share/a", 13),
        ("C:/a", 3),
        ("/a", 1),
    ] {
        assert_eq!(root(&text(s)), Some(len));
    }
    assert_eq!(root(&text("//host")), None);
    assert_eq!(access(&text("uid://a"), true), 0);
    assert_eq!(access(&text("uid://a"), false), 2);
    assert_eq!(access(&text("pipe://a"), true), 3);
}
