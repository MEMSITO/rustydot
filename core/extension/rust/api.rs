//**************************************************************************
//  api.rs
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
use std::collections::HashMap;

// '*' means optional on both sides, '@' permits argument renames, and
// '$' compares enum members by name rather than by declaration order.
type Rules = &'static [(&'static str, &'static [&'static str])];
const GLOBAL: Rules = &[
    ("global_constants", &["value", "is_bitfield"]),
    ("global_enums", &["$values", "is_bitfield"]),
    (
        "utility_functions",
        &["category", "is_vararg", "*return_type", "*@arguments"],
    ),
    ("singletons", &["type"]),
    ("native_structures", &["format"]),
];
const BUILTINS: Rules = &[
    ("members", &["type"]),
    ("constants", &["type", "value"]),
    ("operators", &["return_type"]),
    (
        "methods",
        &[
            "is_vararg",
            "is_static",
            "is_const",
            "*return_type",
            "*@arguments",
        ],
    ),
    ("constructors", &["*@arguments"]),
];
const CLASSES: Rules = &[
    ("constants", &["value"]),
    ("enums", &["is_bitfield", "$values"]),
    (
        "methods",
        &[
            "is_virtual",
            "is_vararg",
            "is_static",
            "is_const",
            "*return_value",
            "*@arguments",
        ],
    ),
    ("signals", &["*@arguments"]),
    ("properties", &["type", "*setter", "*getter", "*index"]),
];

fn compatible(old: &Node, new: &Node, rename: bool) -> bool {
    match (old, new) {
        (Node::Array(a), Node::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| compatible(a, b, rename))
        }
        (Node::Object(a), Node::Object(b)) => a.iter().all(|(key, value)| {
            b.get(key)
                .is_some_and(|v| (rename && key == "name") || compatible(value, v, rename))
        }),
        _ => old == new,
    }
}

fn key(section: &str, item: &Node) -> Option<String> {
    let mut name = item
        .field(if section == "constructors" {
            "index"
        } else {
            "name"
        })?
        .text()
        .to_owned();
    if section == "operators" {
        if let Some(right) = item.field("right_type") {
            name.push(' ');
            name.push_str(right.text());
        }
    }
    Some(name)
}

#[derive(Default)]
struct Validation(Vec<String>);

impl Validation {
    fn compare(&mut self, old: &Node, new: &Node, path: &str, section: &str, fields: &[&str]) {
        if old.field(section).is_none() {
            return;
        }
        if !matches!(old.field(section), Some(Node::Array(_)))
            || !matches!(new.field(section), Some(Node::Array(_)))
        {
            self.0
                .push(format!("Missing or invalid array: {path}{section}"));
            return;
        }
        let current: HashMap<_, _> = new
            .list(section)
            .iter()
            .filter_map(|v| Some((key(section, v)?, v)))
            .collect();
        for before in old.list(section) {
            let Some(name) = key(section, before) else {
                self.0
                    .push(format!("Missing identifier in {path}{section}"));
                continue;
            };
            let full = format!("{path}{section}/{name}");
            let Some(&after) = current.get(&name) else {
                self.0.push(format!("API was removed: {full}"));
                continue;
            };
            if matches!(section, "classes" | "builtin_classes") {
                let rules = if section == "classes" {
                    CLASSES
                } else {
                    BUILTINS
                };
                for &(group, checks) in rules {
                    self.compare(before, after, &format!("{full}/"), group, checks);
                }
                continue;
            }
            for &rule in fields {
                let field = rule.trim_start_matches(['*', '@', '$']);
                let (a, b) = match (before.field(field), after.field(field)) {
                    (Some(a), Some(b)) => (a, b),
                    (None, None) if rule.starts_with('*') => continue,
                    _ => {
                        self.0
                            .push(format!("Missing or incompatible field: {full}/{field}"));
                        continue;
                    }
                };
                if rule.starts_with('$') {
                    self.compare(before, after, &format!("{full}/"), field, &["value"]);
                    continue;
                }
                if section == "values"
                    && name.ends_with("_MAX")
                    && matches!((a.text().parse::<i64>(),b.text().parse::<i64>()),(Ok(x),Ok(y)) if y>x)
                {
                    continue;
                }
                if !compatible(a, b, rule.contains('@')) {
                    self.0.push(format!(
                        "Field '{full}/{field}' changed value from {a:?} to {b:?}."
                    ));
                }
            }
            if matches!(section, "methods" | "utility_functions") {
                self.check_hash(before, after, &full);
            }
        }
    }

    fn check_hash(&mut self, before: &Node, after: &Node, path: &str) {
        if before.field("hash").is_none() && before.field("is_virtual") == Some(&Node::Bool(true)) {
            return;
        }
        let hash = |n: &Node| n.get("hash").parse::<u64>().ok();
        let (Some(old), Some(new)) = (hash(before), hash(after)) else {
            self.0.push(format!("Missing hash: {path}"));
            return;
        };
        if old != new
            && !after
                .list("hash_compatibility")
                .iter()
                .any(|v| v.text().parse() == Ok(old))
        {
            self.0.push(format!("Error: Hash changed for '{path}', from {old:08X} to {new:08X}. This means that the function has changed and no compatibility function was provided."));
        }
    }

    fn validate(&mut self, old: &Node, new: &Node) {
        let version = |n: &Node| {
            let h = n.field("header")?;
            Some((
                h.get("version_major").parse::<u32>().ok()?,
                h.get("version_minor").parse::<u32>().ok()?,
            ))
        };
        let (Some((major, minor)), Some((current, latest))) = (version(old), version(new)) else {
            self.0.push("Missing or invalid API version".into());
            return;
        };
        if major != current || minor > latest {
            self.0.push(format!(
                "API version {major}.{minor} is incompatible with {current}.{latest}"
            ));
            return;
        }
        for &(section, fields) in GLOBAL {
            self.compare(old, new, "", section, fields);
        }
        for group in ["builtin_classes", "classes"] {
            self.compare(old, new, "", group, &[]);
        }
    }
}

#[no_mangle]
unsafe extern "C" fn godot_extension_validate(
    old: *const u8,
    old_len: usize,
    new: *const u8,
    new_len: usize,
    report: extern "C" fn(*const u8, usize),
) -> i32 {
    let parse = |ptr, len| {
        std::str::from_utf8(std::slice::from_raw_parts(ptr, len))
            .map_err(|e| e.to_string())
            .and_then(Node::parse)
    };
    let mut check = Validation::default();
    match (parse(old, old_len), parse(new, new_len)) {
        (Ok(old), Ok(new)) => check.validate(&old, &new),
        (Err(e), _) | (_, Err(e)) => {
            report(e.as_ptr(), e.len());
            return -1;
        }
    }
    for message in &check.0 {
        report(message.as_ptr(), message.len());
    }
    i32::from(!check.0.is_empty())
}

#[test]
fn compatibility_rules() {
    let old=Node::parse(r#"{"header":{"version_major":4,"version_minor":1},"utility_functions":[{"name":"f","hash":11,"category":"math","is_vararg":false,"arguments":[{"name":"x","type":"float"}]}]}"#).unwrap();
    let new = r#"{"header":{"version_major":4,"version_minor":2},"utility_functions":[{"name":"f","hash":12,"hash_compatibility":[11],"category":"math","is_vararg":false,"arguments":[{"name":"y","type":"float"}]}]}"#;
    let check = |s: &str| {
        let mut result = Validation::default();
        result.validate(&old, &Node::parse(s).unwrap());
        result.0
    };
    assert!(check(new).is_empty());
    assert_eq!(check(&new.replace("float", "int")).len(), 1);
    assert_eq!(check(&new.replace("[11]", "[]")).len(), 1);
    assert_eq!(check(&new.replace("\"f\"", "\"g\"")).len(), 1);
}
