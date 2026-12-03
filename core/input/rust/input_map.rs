//**************************************************************************
//  input_map.rs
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

use std::ffi::{c_char, c_void, CStr};

// Public Key, KeyModifierMask, JoyButton and JoyAxis values used by built-in actions.
const SPECIAL: i32 = 1 << 22;
const BACKSPACE: i32 = SPECIAL | 0x04;
const DOWN: i32 = SPECIAL | 0x12;
const END: i32 = SPECIAL | 0x0E;
const ENTER: i32 = SPECIAL | 0x05;
const ESCAPE: i32 = SPECIAL | 0x01;
const F5: i32 = SPECIAL | 0x20;
const HOME: i32 = SPECIAL | 0x0D;
const INSERT: i32 = SPECIAL | 0x07;
const KEY_DELETE: i32 = SPECIAL | 0x08;
const KP_ENTER: i32 = SPECIAL | 0x06;
const LEFT: i32 = SPECIAL | 0x0F;
const MENU: i32 = SPECIAL | 0x42;
const PAGEDOWN: i32 = SPECIAL | 0x14;
const PAGEUP: i32 = SPECIAL | 0x13;
const QUOTELEFT: i32 = 0x0060;
const RIGHT: i32 = SPECIAL | 0x11;
const SPACE: i32 = 0x0020;
const TAB: i32 = SPECIAL | 0x02;
const UP: i32 = SPECIAL | 0x10;
const CMD_OR_CTRL: i32 = 1 << 24;
const SHIFT: i32 = 1 << 25;
const ALT: i32 = 1 << 26;
const META: i32 = 1 << 27;
const CTRL: i32 = 1 << 28;
const X: i32 = 2;
const Y: i32 = 3;
const DPAD_LEFT: i32 = 13;
const DPAD_RIGHT: i32 = 14;
const DPAD_UP: i32 = 11;
const DPAD_DOWN: i32 = 12;
const LEFT_X: i32 = 0;
const LEFT_Y: i32 = 1;

#[repr(C)]
struct BuiltinEvent {
    kind: i32,
    code: i32,
    value: f32,
}
const fn key(code: i32) -> BuiltinEvent {
    BuiltinEvent {
        kind: 0,
        code,
        value: 0.0,
    }
}
const fn axis(code: i32, value: f32) -> BuiltinEvent {
    BuiltinEvent {
        kind: 3,
        code,
        value,
    }
}
const fn button(code: i32) -> BuiltinEvent {
    BuiltinEvent {
        kind: 4,
        code,
        value: 0.0,
    }
}

// Both action order and binding order are visible through InputMap.
const BUILTINS: &[(&CStr, &[BuiltinEvent])] = &[
    (c"ui_accept", &[key(ENTER), key(KP_ENTER), key(SPACE)]),
    (c"ui_select", &[button(Y), key(SPACE)]),
    (c"ui_cancel", &[key(ESCAPE)]),
    (c"ui_close_dialog", &[key(ESCAPE)]),
    (
        c"ui_close_dialog.macos",
        &[key(b'W' as i32 | META), key(ESCAPE)],
    ),
    (c"ui_focus_next", &[key(TAB)]),
    (c"ui_focus_prev", &[key(TAB | SHIFT)]),
    (
        c"ui_left",
        &[key(LEFT), button(DPAD_LEFT), axis(LEFT_X, -1.0)],
    ),
    (
        c"ui_right",
        &[key(RIGHT), button(DPAD_RIGHT), axis(LEFT_X, 1.0)],
    ),
    (c"ui_up", &[key(UP), button(DPAD_UP), axis(LEFT_Y, -1.0)]),
    (
        c"ui_down",
        &[key(DOWN), button(DPAD_DOWN), axis(LEFT_Y, 1.0)],
    ),
    (c"ui_page_up", &[key(PAGEUP)]),
    (c"ui_page_down", &[key(PAGEDOWN)]),
    (c"ui_home", &[key(HOME)]),
    (c"ui_end", &[key(END)]),
    (c"ui_accessibility_drag_and_drop", &[]),
    (
        c"ui_cut",
        &[key(b'X' as i32 | CMD_OR_CTRL), key(KEY_DELETE | SHIFT)],
    ),
    (
        c"ui_copy",
        &[key(b'C' as i32 | CMD_OR_CTRL), key(INSERT | CMD_OR_CTRL)],
    ),
    (c"ui_focus_mode", &[key(b'M' as i32 | CTRL)]),
    (
        c"ui_paste",
        &[key(b'V' as i32 | CMD_OR_CTRL), key(INSERT | SHIFT)],
    ),
    (c"ui_undo", &[key(b'Z' as i32 | CMD_OR_CTRL)]),
    (
        c"ui_redo",
        &[
            key(b'Z' as i32 | CMD_OR_CTRL | SHIFT),
            key(b'Y' as i32 | CMD_OR_CTRL),
        ],
    ),
    (c"ui_text_completion_query", &[key(SPACE | CTRL)]),
    (
        c"ui_text_completion_accept",
        &[key(TAB), key(ENTER), key(KP_ENTER)],
    ),
    (
        c"ui_text_completion_replace",
        &[key(SHIFT | TAB), key(SHIFT | ENTER), key(SHIFT | KP_ENTER)],
    ),
    (
        c"ui_text_newline",
        &[
            key(ENTER),
            key(KP_ENTER),
            key(SHIFT | ENTER),
            key(SHIFT | KP_ENTER),
        ],
    ),
    (
        c"ui_text_newline_blank",
        &[key(ENTER | CMD_OR_CTRL), key(KP_ENTER | CMD_OR_CTRL)],
    ),
    (
        c"ui_text_newline_above",
        &[
            key(ENTER | SHIFT | CMD_OR_CTRL),
            key(KP_ENTER | SHIFT | CMD_OR_CTRL),
        ],
    ),
    (c"ui_text_indent", &[key(TAB)]),
    (c"ui_text_dedent", &[key(TAB | SHIFT)]),
    (
        c"ui_text_backspace",
        &[key(BACKSPACE), key(BACKSPACE | SHIFT)],
    ),
    (c"ui_text_backspace_word", &[key(BACKSPACE | CMD_OR_CTRL)]),
    (c"ui_text_backspace_word.macos", &[key(BACKSPACE | ALT)]),
    (c"ui_text_backspace_all_to_left", &[]),
    (
        c"ui_text_backspace_all_to_left.macos",
        &[key(BACKSPACE | CMD_OR_CTRL)],
    ),
    (c"ui_text_delete", &[key(KEY_DELETE)]),
    (c"ui_text_delete_word", &[key(KEY_DELETE | CMD_OR_CTRL)]),
    (c"ui_text_delete_word.macos", &[key(KEY_DELETE | ALT)]),
    (c"ui_text_delete_all_to_right", &[]),
    (
        c"ui_text_delete_all_to_right.macos",
        &[key(KEY_DELETE | CMD_OR_CTRL)],
    ),
    (c"ui_text_caret_left", &[key(LEFT)]),
    (c"ui_text_caret_word_left", &[key(LEFT | CMD_OR_CTRL)]),
    (c"ui_text_caret_word_left.macos", &[key(LEFT | ALT)]),
    (c"ui_text_caret_right", &[key(RIGHT)]),
    (c"ui_text_caret_word_right", &[key(RIGHT | CMD_OR_CTRL)]),
    (c"ui_text_caret_word_right.macos", &[key(RIGHT | ALT)]),
    (c"ui_text_caret_up", &[key(UP)]),
    (c"ui_text_caret_down", &[key(DOWN)]),
    (c"ui_text_caret_line_start", &[key(HOME)]),
    (
        c"ui_text_caret_line_start.macos",
        &[key(b'A' as i32 | CTRL), key(LEFT | CMD_OR_CTRL), key(HOME)],
    ),
    (c"ui_text_caret_line_end", &[key(END)]),
    (
        c"ui_text_caret_line_end.macos",
        &[key(b'E' as i32 | CTRL), key(RIGHT | CMD_OR_CTRL), key(END)],
    ),
    (c"ui_text_caret_page_up", &[key(PAGEUP)]),
    (c"ui_text_caret_page_down", &[key(PAGEDOWN)]),
    (c"ui_text_caret_document_start", &[key(HOME | CMD_OR_CTRL)]),
    (
        c"ui_text_caret_document_start.macos",
        &[key(UP | CMD_OR_CTRL), key(HOME | CMD_OR_CTRL)],
    ),
    (c"ui_text_caret_document_end", &[key(END | CMD_OR_CTRL)]),
    (
        c"ui_text_caret_document_end.macos",
        &[key(DOWN | CMD_OR_CTRL), key(END | CMD_OR_CTRL)],
    ),
    (
        c"ui_text_caret_add_below",
        &[key(DOWN | SHIFT | CMD_OR_CTRL)],
    ),
    (
        c"ui_text_caret_add_below.macos",
        &[key(b'L' as i32 | SHIFT | CMD_OR_CTRL)],
    ),
    (c"ui_text_caret_add_above", &[key(UP | SHIFT | CMD_OR_CTRL)]),
    (
        c"ui_text_caret_add_above.macos",
        &[key(b'O' as i32 | SHIFT | CMD_OR_CTRL)],
    ),
    (c"ui_text_scroll_up", &[key(UP | CMD_OR_CTRL)]),
    (c"ui_text_scroll_up.macos", &[key(UP | CMD_OR_CTRL | ALT)]),
    (c"ui_text_scroll_down", &[key(DOWN | CMD_OR_CTRL)]),
    (
        c"ui_text_scroll_down.macos",
        &[key(DOWN | CMD_OR_CTRL | ALT)],
    ),
    (c"ui_text_select_all", &[key(b'A' as i32 | CMD_OR_CTRL)]),
    (
        c"ui_text_select_word_under_caret",
        &[key(b'G' as i32 | ALT)],
    ),
    (
        c"ui_text_select_word_under_caret.macos",
        &[key(b'G' as i32 | CTRL | META)],
    ),
    (
        c"ui_text_add_selection_for_next_occurrence",
        &[key(b'D' as i32 | CMD_OR_CTRL)],
    ),
    (
        c"ui_text_skip_selection_for_next_occurrence",
        &[key(b'D' as i32 | CMD_OR_CTRL | ALT)],
    ),
    (c"ui_text_clear_carets_and_selection", &[key(ESCAPE)]),
    (c"ui_text_toggle_insert_mode", &[key(INSERT)]),
    (c"ui_menu", &[key(MENU)]),
    (c"ui_text_submit", &[key(ENTER), key(KP_ENTER)]),
    (c"ui_unicode_start", &[key(b'U' as i32 | CTRL | SHIFT)]),
    (c"ui_graph_duplicate", &[key(b'D' as i32 | CMD_OR_CTRL)]),
    (c"ui_graph_delete", &[key(KEY_DELETE)]),
    (c"ui_graph_delete.macos", &[key(BACKSPACE), key(KEY_DELETE)]),
    (c"ui_graph_follow_left", &[key(LEFT | CMD_OR_CTRL)]),
    (c"ui_graph_follow_left.macos", &[key(LEFT | ALT)]),
    (c"ui_graph_follow_right", &[key(RIGHT | CMD_OR_CTRL)]),
    (c"ui_graph_follow_right.macos", &[key(RIGHT | ALT)]),
    (c"ui_filedialog_delete", &[key(KEY_DELETE)]),
    (c"ui_filedialog_up_one_level", &[key(BACKSPACE)]),
    (c"ui_filedialog_refresh", &[key(F5)]),
    (c"ui_filedialog_show_hidden", &[key(b'H' as i32)]),
    (c"ui_filedialog_find", &[key(b'F' as i32 | CMD_OR_CTRL)]),
    (
        c"ui_filedialog_focus_path",
        &[key(b'L' as i32 | CMD_OR_CTRL)],
    ),
    (
        c"ui_filedialog_focus_path.macos",
        &[
            key(b'G' as i32 | CMD_OR_CTRL),
            key(b'L' as i32 | CMD_OR_CTRL),
        ],
    ),
    (c"ui_swap_input_direction", &[key(QUOTELEFT | CMD_OR_CTRL)]),
    (
        c"ui_colorpicker_delete_preset",
        &[button(X), key(KEY_DELETE)],
    ),
    (c"ui_toggle_fullscreen", &[key(ENTER | ALT)]),
    (
        c"ui_toggle_fullscreen.macos",
        &[key(b'F' as i32 | CTRL | META), key(ENTER | ALT)],
    ),
];

#[no_mangle]
extern "C" fn godot_input_builtins(
    context: *mut c_void,
    add: extern "C" fn(*mut c_void, *const c_char, *const BuiltinEvent, usize),
) {
    for &(name, events) in BUILTINS {
        add(context, name.as_ptr(), events.as_ptr(), events.len());
    }
}
