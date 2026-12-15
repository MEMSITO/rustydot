//**************************************************************************
//  stream.rs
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

use std::ffi::c_void;

// Transport callbacks return the transferred byte count or one of these
// negative statuses. The engine owns polling and socket lifetime.
const BUSY: i32 = -1;
const FAILED: i32 = -2;
type Transfer = extern "C" fn(*mut c_void, i32, i32) -> i32;
type Wait = extern "C" fn(*mut c_void) -> bool;

fn transfer(
    len: i32,
    blocking: bool,
    read: bool,
    mut io: impl FnMut(i32, i32) -> i32,
    mut wait: impl FnMut() -> bool,
) -> (i32, i32) {
    let mut done = 0;
    while done < len {
        let left = len - done;
        match io(done, left) {
            BUSY if !blocking => break,
            BUSY if wait() => continue,
            0 if read => return (1, done),
            n if n > 0 && n <= left => {
                done += n;
                // Nonblocking receive returns the first available data. Send
                // keeps draining until the socket would block.
                if read && !blocking {
                    break;
                }
            }
            _ => return (FAILED, done),
        }
    }
    (0, done)
}

#[no_mangle]
unsafe extern "C" fn rd_io_transfer(
    ctx: *mut c_void,
    len: i32,
    blocking: bool,
    read: bool,
    io: Transfer,
    wait: Wait,
    count: *mut i32,
) -> i32 {
    let (status, n) = transfer(
        len,
        blocking,
        read,
        |offset, left| io(ctx, offset, left),
        || wait(ctx),
    );
    unsafe { count.write(n) };
    status
}

#[test]
fn partial_io() {
    let mut calls = [2, BUSY, 2].into_iter();
    assert_eq!(
        transfer(4, true, true, |_, _| calls.next().unwrap(), || true),
        (0, 4)
    );
    assert_eq!(transfer(4, false, true, |_, _| 2, || false), (0, 2));
    assert_eq!(transfer(4, false, false, |_, _| 2, || false), (0, 4));
    assert_eq!(
        transfer(
            4,
            true,
            true,
            |offset, _| if offset == 0 { 1 } else { 0 },
            || false
        ),
        (1, 1)
    );
    assert_eq!(transfer(1, true, false, |_, _| 0, || true), (FAILED, 0));
    assert_eq!(transfer(1, true, true, |_, _| BUSY, || false), (FAILED, 0));
}
