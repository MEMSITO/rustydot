//**************************************************************************
//  debug_id.rs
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

// FileAccess can be backed by a package or a virtual filesystem. Read only
// the headers needed to locate each ID and let the caller copy its payload.
use std::ffi::c_void;

type Read = extern "C" fn(*mut c_void, u64, *mut u8, usize) -> bool;
type Emit = extern "C" fn(*mut c_void, u64, u32, IdFormat);
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq)]
enum IdFormat {
    Hex,
    MachUuid,
    CodeView,
}

struct Reader<F> {
    read: F,
    length: u64,
}

impl<F: Fn(u64, &mut [u8]) -> bool> Reader<F> {
    fn bytes<const N: usize>(&self, pos: u64) -> Option<[u8; N]> {
        let mut buffer = [0; N];
        (pos.checked_add(N as u64)? <= self.length && (self.read)(pos, &mut buffer))
            .then_some(buffer)
    }

    fn number(&self, pos: u64, wide: bool, big: bool) -> Option<u64> {
        if wide {
            let b = self.bytes(pos)?;
            Some(if big {
                u64::from_be_bytes(b)
            } else {
                u64::from_le_bytes(b)
            })
        } else {
            let b = self.bytes(pos)?;
            Some(u64::from(if big {
                u32::from_be_bytes(b)
            } else {
                u32::from_le_bytes(b)
            }))
        }
    }

    fn half(&self, pos: u64, big: bool) -> Option<u64> {
        let b = self.bytes(pos)?;
        Some(u64::from(if big {
            u16::from_be_bytes(b)
        } else {
            u16::from_le_bytes(b)
        }))
    }

    fn elf(&self, emit: &mut impl FnMut(u64, u32, IdFormat)) -> Option<()> {
        let wide = match self.bytes::<1>(4)?[0] {
            1 => false,
            2 => true,
            _ => return None,
        };
        let big = self.bytes::<1>(5)?[0] == 2;
        let (table_field, count_field, offset_field, stride) = if wide {
            (40, 60, 24, 64)
        } else {
            (32, 48, 16, 40)
        };
        let table = self.number(table_field, wide, big)?;
        let count = self.half(count_field, big)?;
        let names_index = self.half(count_field + 2, big)?;
        if names_index >= count || table.checked_add(count * stride)? > self.length {
            return None;
        }
        let names_header = table + names_index * stride + offset_field;
        let names = self.number(names_header, wide, big)?;
        let names_len = self.number(names_header + if wide { 8 } else { 4 }, wide, big)?;
        let name = b".note.gnu.build-id\0";
        for i in 0..count {
            let section = table + i * stride;
            let idx = self.number(section, false, big)?;
            if idx + name.len() as u64 > names_len || self.bytes(names.checked_add(idx)?)? != *name
            {
                continue;
            }
            let note = self.number(section + offset_field, wide, big)?;
            let namesz = self.number(note, false, big)?;
            let size = self.number(note.checked_add(4)?, false, big)? as u32;
            if size != 0 {
                emit(
                    note.checked_add(12 + ((namesz + 3) & !3))?,
                    size,
                    IdFormat::Hex,
                );
                break;
            }
        }
        Some(())
    }

    fn pe(&self, emit: &mut impl FnMut(u64, u32, IdFormat)) -> Option<()> {
        let pe = self.number(60, false, false)?;
        if self.bytes::<4>(pe)? != *b"PE\0\0" {
            return None;
        }
        let count = self.half(pe + 6, false)?;
        let table = pe + 24 + self.half(pe + 20, false)?;
        for i in 0..count {
            let section = table + i * 40;
            if self.bytes::<8>(section)? != *b".buildid" {
                continue;
            }
            let size = self.number(section + 16, false, false)?;
            let offset = self.number(section + 20, false, false)?;
            for n in 0..size / 28 {
                let record = offset + n * 28;
                if self.number(record + 12, false, false)? != 2 {
                    continue;
                }
                let len = self.number(record + 16, false, false)? as u32;
                let data = self.number(record + 24, false, false)?;
                if len < 4 || self.bytes::<4>(data)? != *b"RSDS" {
                    continue;
                }
                let format = if len == 25 {
                    IdFormat::CodeView
                } else {
                    IdFormat::Hex
                };
                emit(data + 4, len - 4, format);
                break;
            }
            break;
        }
        Some(())
    }

    fn macho(
        &self,
        base: u64,
        limit: u64,
        emit: &mut impl FnMut(u64, u32, IdFormat),
    ) -> Option<()> {
        let magic = u32::from_le_bytes(self.bytes(base)?);
        let (wide, big) = match magic {
            0xfeedface => (false, false),
            0xcefaedfe => (false, true),
            0xfeedfacf => (true, false),
            0xcffaedfe => (true, true),
            _ => return None,
        };
        let count = self.number(base.checked_add(16)?, false, big)?;
        let mut pos = base.checked_add(if wide { 32 } else { 28 })?;
        let commands_end = pos.checked_add(self.number(base.checked_add(20)?, false, big)?)?;
        if commands_end > limit {
            return None;
        }
        for _ in 0..count {
            if pos.checked_add(8)? > commands_end {
                return None;
            }
            let cmd = self.number(pos, false, big)?;
            let size = self.number(pos.checked_add(4)?, false, big)? as u32;
            if size < 8 || pos.checked_add(u64::from(size))? > commands_end {
                return None;
            }
            if cmd == 0x1b {
                emit(
                    pos.checked_add(8)?,
                    size - 8,
                    if size == 24 {
                        IdFormat::MachUuid
                    } else {
                        IdFormat::Hex
                    },
                );
                break;
            }
            pos = pos.checked_add(u64::from(size))?;
        }
        Some(())
    }

    fn parse(&self, mut emit: impl FnMut(u64, u32, IdFormat)) -> bool {
        let Some(magic) = self.bytes(0) else {
            return false;
        };
        let mut bounded_emit = |pos: u64, size: u32, fmt| {
            if pos
                .checked_add(u64::from(size))
                .is_some_and(|end| end <= self.length)
            {
                emit(pos, size, fmt);
            }
        };
        match u32::from_le_bytes(magic) {
            0x464c457f => {
                self.elf(&mut bounded_emit);
            }
            m if m & 0xffff == 0x5a4d => {
                self.pe(&mut bounded_emit);
            }
            0xfeedface | 0xcefaedfe | 0xfeedfacf | 0xcffaedfe => {
                self.macho(0, self.length, &mut bounded_emit);
            }
            m @ (0xcafebabe | 0xbebafeca | 0xcafebabf | 0xbfbafeca) => {
                let wide = matches!(m, 0xcafebabf | 0xbfbafeca);
                let big = matches!(m, 0xbebafeca | 0xbfbafeca);
                if let Some(count) = self.number(4, false, big) {
                    let stride = if wide { 32 } else { 20 };
                    for i in 0..count.min(self.length.saturating_sub(8) / stride) {
                        let offset_field = 16 + i * stride;
                        let Some(base) = self.number(offset_field, wide, big) else {
                            break;
                        };
                        let Some(size) =
                            self.number(offset_field + if wide { 8 } else { 4 }, wide, big)
                        else {
                            break;
                        };
                        if let Some(end) = base.checked_add(size).filter(|&end| end <= self.length)
                        {
                            self.macho(base, end, &mut bounded_emit);
                        }
                    }
                }
            }
            _ => return false,
        }
        true
    }
}

#[no_mangle]
extern "C" fn godot_os_debug_ids(ctx: *mut c_void, length: u64, read: Read, emit: Emit) -> bool {
    let reader = Reader {
        length,
        read: |pos, out: &mut [u8]| read(ctx, pos, out.as_mut_ptr(), out.len()),
    };
    reader.parse(|pos, size, fmt| emit(ctx, pos, size, fmt))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(bytes: &[u8]) -> Vec<(IdFormat, &[u8])> {
        let reader = Reader {
            length: bytes.len() as u64,
            read: |pos: u64, out: &mut [u8]| {
                let pos = pos as usize;
                out.copy_from_slice(&bytes[pos..pos + out.len()]);
                true
            },
        };
        let mut ids = vec![];
        reader.parse(|pos, len, fmt| ids.push((fmt, &bytes[pos as usize..][..len as usize])));
        ids
    }

    #[test]
    fn elf32_build_id() {
        let mut file = [0u8; 200];
        file[..6].copy_from_slice(b"\x7fELF\x01\x01");
        file[32] = 52; // Section header table.
        file[46] = 40;
        file[48] = 2;
        file[50] = 0; // Section 0 supplies names.
        file[68] = 132;
        file[72] = 20;
        file[92] = 1; // Section 1 contains the build ID.
        file[108] = 152;
        file[112] = 20;
        file[133..152].copy_from_slice(b".note.gnu.build-id\0");
        file[152] = 4;
        file[156] = 4;
        file[160] = 3;
        file[164..168].copy_from_slice(b"GNU\0");
        file[168..172].copy_from_slice(b"test");
        assert_eq!(ids(&file), [(IdFormat::Hex, b"test".as_slice())]);
        assert!(ids(&file[..170]).is_empty());
    }

    #[test]
    fn pe_codeview_and_short_record() {
        let mut file = [0u8; 184];
        file[..2].copy_from_slice(b"MZ");
        file[60] = 64;
        file[64..68].copy_from_slice(b"PE\0\0");
        file[70] = 1;
        file[88..96].copy_from_slice(b".buildid");
        file[104] = 28;
        file[108] = 128;
        file[140] = 2;
        file[144] = 25;
        file[152] = 156;
        file[156..160].copy_from_slice(b"RSDS");
        assert_eq!(ids(&file), [(IdFormat::CodeView, &file[160..181])]);
        file[144] = 3;
        assert!(ids(&file).is_empty());
    }

    #[test]
    fn universal_macho_respects_slice_order_and_bounds() {
        let mut file = [0u8; 176];
        file[..4].copy_from_slice(&0xcafebabeu32.to_be_bytes());
        file[7] = 2;
        for (index, offset) in [120usize, 64].into_iter().enumerate() {
            file[19 + index * 20] = offset as u8;
            file[23 + index * 20] = 56;
            let header = &mut file[offset..offset + 56];
            header[..4].copy_from_slice(&0xfeedfacfu32.to_le_bytes());
            header[16] = 1;
            header[20] = 24;
            header[32] = 0x1b;
            header[36] = 24;
            header[40..56].fill(index as u8);
        }
        assert_eq!(
            ids(&file),
            [
                (IdFormat::MachUuid, &file[160..176]),
                (IdFormat::MachUuid, &file[104..120])
            ]
        );
        file[23] = 40;
        assert_eq!(ids(&file), [(IdFormat::MachUuid, &file[104..120])]);
    }
}
