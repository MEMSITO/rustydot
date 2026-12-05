//**************************************************************************
//  intern.rs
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

// C++ serializes all access under the StringName mutex. The immutable name
// buffer and its C++ entry stay alive until rd_name_remove, even if a last
// unref races with another thread interning the same name.
struct Entry {
    hash: u32,
    data: *mut c_void,
    name: *const u32,
    len: usize,
}

pub struct NameTable {
    buckets: Box<[Vec<Entry>]>,
}

impl NameTable {
    fn bucket(&self, hash: u32) -> usize {
        hash as usize % self.buckets.len()
    }

    unsafe fn find(&self, hash: u32, len: usize, matches: impl Fn(&[u32]) -> bool) -> *mut c_void {
        self.buckets[self.bucket(hash)]
            .iter()
            .rev()
            .find(|e| e.hash == hash && e.len == len && matches(input(e.name, e.len)))
            .map_or(std::ptr::null_mut(), |e| e.data)
    }
}

#[no_mangle]
pub extern "C" fn rd_name_table_new() -> *mut NameTable {
    let buckets = (0..16384).map(|_| Vec::new()).collect();
    Box::into_raw(Box::new(NameTable { buckets }))
}

#[no_mangle]
pub unsafe extern "C" fn rd_name_table_free(table: *mut NameTable) {
    drop(Box::from_raw(table));
}

#[no_mangle]
pub unsafe extern "C" fn rd_name_find(
    table: &NameTable,
    hash: u32,
    src: *const u32,
    len: usize,
) -> *mut c_void {
    let key = input(src, len);
    table.find(hash, len, |name| name == key)
}

#[no_mangle]
pub unsafe extern "C" fn rd_name_find_bytes(
    table: &NameTable,
    hash: u32,
    src: *const u8,
    len: usize,
) -> *mut c_void {
    let key = input(src, len);
    table.find(hash, len, |name| {
        name.iter().copied().eq(key.iter().copied().map(u32::from))
    })
}

#[no_mangle]
pub extern "C" fn rd_name_insert(
    table: &mut NameTable,
    hash: u32,
    data: *mut c_void,
    name: *const u32,
    len: usize,
) {
    let i = table.bucket(hash);
    table.buckets[i].push(Entry {
        hash,
        data,
        name,
        len,
    });
}

#[no_mangle]
pub extern "C" fn rd_name_remove(table: &mut NameTable, hash: u32, data: *mut c_void) {
    let i = table.bucket(hash);
    let bucket = &mut table.buckets[i];
    if let Some(index) = bucket.iter().position(|e| e.data == data) {
        bucket.remove(index);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removing_one_entry_preserves_colliding_names() {
        let first = [u32::from('a')];
        let second = [u32::from('b')];
        let a = first.as_ptr().cast_mut().cast::<c_void>();
        let b = second.as_ptr().cast_mut().cast::<c_void>();
        unsafe {
            let table = &mut *rd_name_table_new();
            rd_name_insert(table, 17, a, first.as_ptr(), 1);
            rd_name_insert(table, 17, b, second.as_ptr(), 1);
            assert_eq!(rd_name_find_bytes(table, 17, b"a".as_ptr(), 1), a);
            rd_name_remove(table, 17, a);
            assert!(rd_name_find(table, 17, first.as_ptr(), 1).is_null());
            assert_eq!(rd_name_find(table, 17, second.as_ptr(), 1), b);
            rd_name_table_free(table);
        }
    }
}
