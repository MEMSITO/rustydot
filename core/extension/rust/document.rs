//**************************************************************************
//  document.rs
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

use crate::io::json::{parse_events, Event};
use std::collections::HashMap;

// The engine's JSON parser provides tokens without building Variants. Keep
// numbers distinct from quoted strings when comparing extension API dumps.
#[derive(Debug, PartialEq)]
pub(super) enum Node {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Object(HashMap<String, Node>),
    Array(Vec<Node>),
}

impl Node {
    pub fn text(&self) -> &str {
        match self {
            Self::String(s) | Self::Number(s) => s,
            Self::Bool(true) => "1",
            Self::Bool(false) => "0",
            _ => "",
        }
    }
    pub fn field(&self, k: &str) -> Option<&Self> {
        match self {
            Self::Object(fields) => fields.get(k),
            _ => None,
        }
    }
    pub fn get(&self, k: &str) -> &str {
        self.field(k).map_or("", Self::text)
    }
    pub fn list(&self, k: &str) -> &[Self] {
        match self.field(k) {
            Some(Self::Array(items)) => items,
            _ => &[],
        }
    }

    pub fn parse(json: &str) -> Result<Self, String> {
        let mut stack = vec![(String::new(), Self::Array(Vec::new()))];
        parse_events(json, 64, |event, chars, value| {
            let string = || chars.iter().filter_map(|&c| char::from_u32(c)).collect();
            let node = match event {
                Event::Key => {
                    stack.last_mut().unwrap().0 = string();
                    return;
                }
                Event::Array | Event::Object => {
                    let node = if event == Event::Array {
                        Self::Array(Vec::new())
                    } else {
                        Self::Object(HashMap::new())
                    };
                    stack.push((String::new(), node));
                    return;
                }
                Event::End => stack.pop().unwrap().1,
                Event::String => Self::String(string()),
                Event::Number => Self::Number(value.to_string()),
                Event::Bool => Self::Bool(value != 0.0),
                Event::Null => Self::Null,
                _ => return,
            };
            let (key, parent) = stack.last_mut().unwrap();
            match parent {
                Self::Array(items) => items.push(node),
                Self::Object(fields) => {
                    fields.insert(std::mem::take(key), node);
                }
                _ => unreachable!(),
            }
        })?;
        let Self::Array(mut root) = stack.pop().unwrap().1 else {
            unreachable!()
        };
        root.pop().ok_or_else(|| "Missing JSON root".into())
    }
}
