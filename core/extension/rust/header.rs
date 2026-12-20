//**************************************************************************
//  header.rs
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

use super::document::Node;
use std::{ffi::c_void, fmt::Write};

const FILE_HEADER: &str = r#"/**************************************************************************/
/*  gdextension_interface.h                                               */
"#;
const INTRO: &str = r#"
#pragma once

/* This is a C class header, you can copy it and use it directly in your own binders.
 * Together with the `extension_api.json` file, you should be able to generate any binder.
 */

#ifndef __cplusplus
#include <stddef.h>
#include <stdint.h>

typedef uint32_t char32_t;
typedef uint16_t char16_t;
#else
#include <cstddef>
#include <cstdint>

extern "C" {
#endif

"#;
const OUTRO: &str = r#"#ifdef __cplusplus
}
#endif
"#;

impl Node {
    fn lines(&self, k: &str) -> impl Iterator<Item = &str> {
        self.list(k).iter().map(Node::text)
    }

    fn deprecated(&self) -> Option<String> {
        let d = self.field("deprecated")?;
        let mut result = format!("Deprecated in Godot {}.", d.get("since"));
        if let Some(msg) = d.field("message") {
            write!(result, " {}", msg.text()).unwrap();
        }
        if let Some(name) = d.field("replace_with") {
            write!(result, " Use `{}` instead.", name.text()).unwrap();
        }
        Some(result)
    }

    fn doc(&self, out: &mut String, indent: &str) {
        let lines = self.list("description");
        if lines.is_empty() {
            return;
        }
        if lines.len() == 1 {
            writeln!(out, "{indent}/* {} */", lines[0].text()).unwrap();
            return;
        }
        for (i, line) in lines.iter().enumerate() {
            out.push_str(indent);
            out.push_str(if i == 0 { "/*" } else { " *" });
            if !line.text().is_empty() {
                out.push(' ');
                out.push_str(line.text());
            }
            out.push('\n');
        }
        writeln!(out, "{indent} */").unwrap();
    }

    fn function(&self, name: &str) -> String {
        let args = self
            .list("arguments")
            .iter()
            .map(|a| declaration(a.get("type"), a.get("name")))
            .collect::<Vec<_>>()
            .join(", ");
        let ret = self.field("return_value").map_or("void", |r| r.get("type"));
        declaration(ret, &format!("(*{name})({args})"))
    }

    fn write_type(&self, out: &mut String) {
        self.doc(out, "");
        let name = self.get("name");
        let comment = self
            .deprecated()
            .map_or(String::new(), |d| format!(" /* {d} */"));
        let kind = self.get("kind");
        let decl = match kind {
            "handle" => declaration(
                if self.get("is_const") == "1" {
                    "const void*"
                } else {
                    "void*"
                },
                name,
            ),
            "alias" => declaration(self.get("type"), name),
            "function" => self.function(name),
            "enum" | "struct" => {
                writeln!(out, "typedef {kind} {{").unwrap();
                for value in self.list("values") {
                    value.doc(out, "\t");
                    writeln!(out, "\t{} = {},", value.get("name"), value.get("value")).unwrap();
                }
                for m in self.list("members") {
                    m.doc(out, "\t");
                    writeln!(out, "\t{};", declaration(m.get("type"), m.get("name"))).unwrap();
                }
                writeln!(out, "}} {name};{comment}\n").unwrap();
                return;
            }
            _ => return,
        };
        writeln!(out, "typedef {decl};{comment}").unwrap();
    }

    fn interface(&self, out: &mut String) {
        let name = self.get("name");
        writeln!(out, "/**\n * @name {name}\n * @since {}", self.get("since")).unwrap();
        if let Some(d) = self.deprecated() {
            writeln!(out, " * @deprecated {d}").unwrap();
        }
        for (i, line) in self.lines("description").enumerate() {
            if i < 2 {
                out.push_str(" *\n");
            }
            out.push_str(" *");
            if !line.is_empty() {
                out.push(' ');
                out.push_str(line);
            }
            out.push('\n');
        }
        for (i, arg) in self.list("arguments").iter().enumerate() {
            if i == 0 {
                out.push_str(" *\n");
            }
            write!(out, " * @param {}", arg.get("name")).unwrap();
            arg.inline_description(out);
        }
        if let Some(ret) = self.field("return_value") {
            out.push_str(" *\n * @return");
            ret.inline_description(out);
        }
        for (i, see) in self.lines("see").enumerate() {
            if i == 0 {
                out.push_str(" *\n");
            }
            writeln!(out, " * @see {see}").unwrap();
        }
        // Historical spellings are part of the public C interface.
        let mut ty = self.get("legacy_type_name").to_owned();
        if ty.is_empty() {
            ty.push_str("GDExtensionInterface");
            for word in name.split('_') {
                let mut chars = word.chars();
                if let Some(first) = chars.next() {
                    ty.push(first.to_ascii_uppercase());
                    ty.push_str(chars.as_str());
                }
            }
        }
        writeln!(out, " */\ntypedef {};\n", self.function(&ty)).unwrap();
    }

    fn inline_description(&self, out: &mut String) {
        for line in self.lines("description") {
            out.push(' ');
            out.push_str(line);
        }
        out.push('\n');
    }
}

fn declaration(ty: &str, name: &str) -> String {
    if let Some(base) = ty.strip_suffix('*') {
        format!("{base} *{name}")
    } else if name.is_empty() {
        ty.to_owned()
    } else {
        format!("{ty} {name}")
    }
}

fn generate(json: &str) -> Option<String> {
    let data = Node::parse(json).ok()?;
    if data.list("types").is_empty() || data.list("interface").is_empty() {
        return None;
    }
    let mut out = FILE_HEADER.to_owned();
    for line in data.lines("_copyright") {
        writeln!(out, "{line}").unwrap();
    }
    out.push_str(INTRO);
    for ty in data.list("types") {
        ty.write_type(&mut out);
    }
    for func in data.list("interface") {
        func.interface(&mut out);
    }
    out.push_str(OUTRO);
    Some(out)
}

#[no_mangle]
unsafe extern "C" fn godot_extension_header(
    json: *const u8,
    len: usize,
    ctx: *mut c_void,
    write: extern "C" fn(*mut c_void, *const u8, usize),
) -> bool {
    let Ok(json) = std::str::from_utf8(std::slice::from_raw_parts(json, len)) else {
        return false;
    };
    let Some(header) = generate(json) else {
        return false;
    };
    write(ctx, header.as_ptr(), header.len());
    true
}

#[test]
fn exported_header() {
    let header = generate(include_str!("../gdextension_interface.json")).unwrap();
    assert!(header.contains("typedef const void *GDExtensionConstVariantPtr;"));
    assert!(header.contains("(*GDExtensionInterfaceGetProcAddress)(const char *p_function_name);"));
    assert!(header.ends_with(OUTRO));
    assert!(generate("{").is_none());
}
