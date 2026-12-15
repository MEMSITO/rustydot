//**************************************************************************
//  packed_data.rs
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

// PackedDataContainer keeps a sorted hash table of (hash, key, value)
// offsets for dictionaries and a flat offset table for arrays.
const DICT: u32 = u32::MAX;
const ARRAY: u32 = DICT - 1;

fn word(data: &[u8], offset: usize) -> Option<u32> {
    let bytes = data.get(offset..)?.get(..4)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}

struct Table<'a> {
    entries: &'a [u8],
    stride: usize,
}

impl<'a> Table<'a> {
    fn new(data: &'a [u8], offset: u32) -> Option<Self> {
        let header = data.get(offset as usize..)?;
        let stride = match word(header, 0)? {
            DICT => 12,
            ARRAY => 4,
            _ => return None,
        };
        let count = word(header, 4)? as usize;
        let entries = header.get(8..)?.get(..count.checked_mul(stride)?)?;
        Some(Self { entries, stride })
    }

    fn len(&self) -> usize {
        self.entries.len() / self.stride
    }

    fn entry(&self, index: usize) -> Option<u32> {
        if index >= self.len() {
            return None;
        }
        let offset = index * self.stride + if self.stride == 12 { 4 } else { 0 };
        word(self.entries, offset)
    }

    fn find(&self, hash: u32, start: usize) -> Option<usize> {
        if self.stride != 12 {
            return None;
        }
        let mut low = start;
        let mut high = self.len();
        while low < high {
            let mid = low + (high - low) / 2;
            if word(self.entries, mid * 12)? < hash {
                low = mid + 1;
            } else {
                high = mid;
            }
        }
        (low < self.len() && word(self.entries, low * 12)? == hash).then_some(low)
    }
}

#[no_mangle]
unsafe extern "C" fn rd_io_table_size(data: *const u8, len: usize, offset: u32) -> i32 {
    Table::new(unsafe { input(data, len) }, offset).map_or(-1, |t| t.len() as i32)
}

#[no_mangle]
unsafe extern "C" fn rd_io_table_entry(
    data: *const u8,
    len: usize,
    offset: u32,
    index: i32,
) -> i64 {
    Table::new(unsafe { input(data, len) }, offset)
        .and_then(|t| t.entry(index as usize))
        .map_or(-1, i64::from)
}

// Return one candidate at a time so Variant equality stays in the engine.
#[no_mangle]
unsafe extern "C" fn rd_io_table_find(
    data: *const u8,
    len: usize,
    offset: u32,
    hash: u32,
    start: u32,
    key: *mut u32,
    value: *mut u32,
) -> i32 {
    let Some(t) = Table::new(unsafe { input(data, len) }, offset) else {
        return -1;
    };
    let Some(i) = t.find(hash, start as usize) else {
        return -1;
    };
    let (Some(k), Some(v)) = (word(t.entries, i * 12 + 4), word(t.entries, i * 12 + 8)) else {
        return -1;
    };
    unsafe {
        key.write(k);
        value.write(v);
    }
    i as i32
}

#[test]
fn collisions_and_short_tables() {
    let data: Vec<_> = [DICT, 3, 5, 100, 200, 5, 101, 201, 7, 102, 202]
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .collect();
    let table = Table::new(&data, 0).unwrap();
    assert_eq!(table.find(5, 0), Some(0));
    assert_eq!(table.find(5, 1), Some(1));
    assert_eq!(table.find(5, 2), None);
    assert_eq!(table.entry(2), Some(102));
    assert!(Table::new(&data[..data.len() - 1], 0).is_none());
    assert!(Table::new(&data, u32::MAX).is_none());
}
