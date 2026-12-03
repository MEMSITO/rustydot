//**************************************************************************
//  features.rs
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

#[repr(C)]
struct Features {
    debug: bool,
    tools: bool,
    threads: bool,
    simulator: bool,
    armv7a: bool,
    armv7s: bool,
    movie: bool,
    editor_hint: bool,
    embedded: bool,
}

// 1/0 are definitive answers. -1 allows platform, server and project tags.
#[no_mangle]
unsafe extern "C" fn godot_os_feature(name: *const u32, len: usize, f: &Features) -> i32 {
    let mut ascii = [0; 24];
    if len > ascii.len() {
        return -1;
    }
    for (dst, &src) in ascii.iter_mut().zip(std::slice::from_raw_parts(name, len)) {
        let Ok(c) = u8::try_from(src) else { return -1 };
        *dst = c;
    }
    let present = match &ascii[..len] {
        b"movie" => return i32::from(f.movie),
        b"editor_hint" if f.tools => return i32::from(f.editor_hint),
        b"editor_runtime" if f.tools => return i32::from(!f.editor_hint),
        b"embedded_in_editor" if f.tools => return i32::from(f.embedded),
        b"threads" => return i32::from(f.threads),
        b"nothreads" => return i32::from(!f.threads),
        b"debug" => f.debug,
        b"editor" => f.tools,
        b"template" => !f.tools,
        b"template_debug" => !f.tools && f.debug,
        b"template_release" | b"release" => !f.tools && !f.debug,
        b"double" => cfg!(feature = "double_precision"),
        b"single" => !cfg!(feature = "double_precision"),
        b"64" => cfg!(target_pointer_width = "64"),
        b"32" => cfg!(target_pointer_width = "32"),
        b"x86_64" => cfg!(target_arch = "x86_64"),
        b"x86_32" => cfg!(target_arch = "x86"),
        b"x86" => cfg!(any(target_arch = "x86", target_arch = "x86_64")),
        b"arm64" => cfg!(target_arch = "aarch64"),
        b"arm32" => cfg!(target_arch = "arm"),
        b"arm" => cfg!(any(target_arch = "arm", target_arch = "aarch64")),
        b"armv7a" => f.armv7a,
        b"armv7s" => f.armv7s,
        b"armv7" => f.armv7a || f.armv7s,
        b"universal" => cfg!(all(
            target_os = "macos",
            any(target_arch = "x86_64", target_arch = "aarch64")
        )),
        b"simulator" => f.simulator,
        b"riscv" => cfg!(any(target_arch = "riscv32", target_arch = "riscv64")),
        b"rv64" => cfg!(target_arch = "riscv64"),
        b"ppc" => cfg!(any(target_arch = "powerpc", target_arch = "powerpc64")),
        b"ppc64" => cfg!(target_arch = "powerpc64"),
        b"wasm" => cfg!(any(target_arch = "wasm32", target_arch = "wasm64")),
        b"wasm32" => cfg!(target_arch = "wasm32"),
        b"wasm64" => cfg!(target_arch = "wasm64"),
        b"loongarch64" => cfg!(target_arch = "loongarch64"),
        _ => false,
    };
    if present {
        1
    } else {
        -1
    }
}
