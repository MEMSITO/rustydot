//**************************************************************************
//  manager.rs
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

use super::c_void;
type LevelCallback = extern "C" fn(*mut c_void, i32);

#[no_mangle]
extern "C" fn godot_extension_load_levels(
    level: i32,
    minimum: i32,
    scene: i32,
    first: bool,
    ctx: *mut c_void,
    initialize: LevelCallback,
) -> bool {
    if level < 0 {
        return true;
    }
    if !first && minimum < level.min(scene) {
        return false;
    }
    let start = if first { 0 } else { minimum };
    for i in start..=level {
        initialize(ctx, i);
    }
    true
}

#[no_mangle]
extern "C" fn godot_extension_unload_levels(
    level: i32,
    ctx: *mut c_void,
    deinitialize: LevelCallback,
) {
    for i in (0..=level).rev() {
        deinitialize(ctx, i);
    }
}

#[no_mangle]
extern "C" fn godot_extension_set_level(current: &mut i32, level: i32, initialize: bool) -> bool {
    if (level > *current) != initialize {
        return false;
    }
    *current = if initialize { level } else { level - 1 };
    true
}

#[repr(C)]
struct Changes {
    is_loaded: extern "C" fn(*mut c_void, usize) -> bool,
    is_requested: extern "C" fn(*mut c_void, usize) -> bool,
    library_exists: extern "C" fn(*mut c_void, usize) -> bool,
    write_list: extern "C" fn(*mut c_void),
    remove_list: extern "C" fn(*mut c_void),
    apply: extern "C" fn(*mut c_void, bool, usize) -> i32,
}

// Snapshot both lists before invoking any load callbacks. Libraries without a
// project file (including function-based extensions) can remain loaded.
#[no_mangle]
extern "C" fn godot_extension_apply_changes(
    requested: usize,
    loaded: usize,
    ctx: *mut c_void,
    ops: &Changes,
    reload: &mut bool,
) -> bool {
    let added: Vec<_> = (0..requested)
        .filter(|&i| !(ops.is_loaded)(ctx, i))
        .collect();
    let removed: Vec<_> = (0..loaded)
        .filter(|&i| !(ops.is_requested)(ctx, i) && !(ops.library_exists)(ctx, i))
        .collect();
    if requested == 0 {
        (ops.remove_list)(ctx);
    } else if !added.is_empty() || !removed.is_empty() {
        (ops.write_list)(ctx);
    }
    // Do not short-circuit the remaining updates on a restart request.
    let mut restart = false;
    *reload = false;
    for (load, indices) in [(true, added), (false, removed)] {
        for i in indices {
            match (ops.apply)(ctx, load, i) {
                OK => *reload = true,
                NEEDS_RESTART => restart = true,
                _ => {}
            }
        }
    }
    restart
}

const OK: i32 = 0;
const NEEDS_RESTART: i32 = 4;

#[repr(C)]
struct Reload {
    prepare: extern "C" fn(*mut c_void) -> bool,
    unload: extern "C" fn(*mut c_void) -> i32,
    clear_bindings: extern "C" fn(*mut c_void),
    close: extern "C" fn(*mut c_void),
    open: extern "C" fn(*mut c_void) -> i32,
    initialize: extern "C" fn(*mut c_void) -> i32,
    restore: extern "C" fn(*mut c_void),
    notify: extern "C" fn(*mut c_void),
}

#[no_mangle]
extern "C" fn godot_extension_reload(ctx: *mut c_void, ops: &Reload) -> i32 {
    // A failed attempt can leave the library closed. Retrying must not
    // deinitialize it twice or discard the saved instance state.
    if (ops.prepare)(ctx) {
        let status = (ops.unload)(ctx);
        (ops.clear_bindings)(ctx);
        if status != OK {
            return status;
        }
        (ops.close)(ctx);
    }
    let status = (ops.open)(ctx);
    if status != OK {
        return status;
    }
    let status = (ops.initialize)(ctx);
    if status != OK {
        return status;
    }
    // Scripts can observe instances as soon as the loaded signal is emitted.
    (ops.restore)(ctx);
    (ops.notify)(ctx);
    OK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_and_restart_boundary() {
        extern "C" fn record(ctx: *mut c_void, level: i32) {
            unsafe {
                (*ctx.cast::<Vec<i32>>()).push(level);
            }
        }
        let mut levels = Vec::<i32>::new();
        let ctx = std::ptr::from_mut(&mut levels).cast();
        assert!(godot_extension_load_levels(3, 2, 2, true, ctx, record));
        godot_extension_unload_levels(3, ctx, record);
        assert!(!godot_extension_load_levels(3, 1, 2, false, ctx, record));
        assert!(godot_extension_load_levels(3, 2, 2, false, ctx, record));
        assert_eq!(levels, [0, 1, 2, 3, 3, 2, 1, 0, 2, 3]);
        let mut level = -1;
        assert!(godot_extension_set_level(&mut level, 2, true));
        assert!(!godot_extension_set_level(&mut level, 2, true));
        assert!(!godot_extension_set_level(&mut level, 3, false));
        assert!(godot_extension_set_level(&mut level, 2, false));
        assert_eq!(level, 1);
    }

    #[derive(Default)]
    struct Mock {
        open: bool,
        unload_status: i32,
        open_status: i32,
        log: Vec<&'static str>,
    }

    fn mock<'a>(ctx: *mut c_void) -> &'a mut Mock {
        unsafe { &mut *ctx.cast::<Mock>() }
    }
    extern "C" fn prepare(ctx: *mut c_void) -> bool {
        mock(ctx).log.push("prepare");
        mock(ctx).open
    }
    extern "C" fn unload(ctx: *mut c_void) -> i32 {
        mock(ctx).log.push("unload");
        mock(ctx).unload_status
    }
    extern "C" fn clear_bindings(ctx: *mut c_void) {
        mock(ctx).log.push("clear");
    }
    extern "C" fn close(ctx: *mut c_void) {
        mock(ctx).log.push("close");
        mock(ctx).open = false;
    }
    extern "C" fn open(ctx: *mut c_void) -> i32 {
        mock(ctx).log.push("open");
        mock(ctx).open_status
    }
    extern "C" fn initialize(ctx: *mut c_void) -> i32 {
        mock(ctx).log.push("initialize");
        OK
    }
    extern "C" fn restore(ctx: *mut c_void) {
        mock(ctx).log.push("restore");
    }
    extern "C" fn notify(ctx: *mut c_void) {
        mock(ctx).log.push("notify");
    }

    #[test]
    fn retry_closed_library_and_restore_before_notification() {
        let ops = Reload {
            prepare,
            unload,
            clear_bindings,
            close,
            open,
            initialize,
            restore,
            notify,
        };
        let mut data = Mock {
            open: true,
            unload_status: NEEDS_RESTART,
            open_status: 1,
            ..Default::default()
        };
        let reload = |m: &mut Mock| godot_extension_reload(std::ptr::from_mut(m).cast(), &ops);
        assert_eq!(reload(&mut data), NEEDS_RESTART);
        assert_eq!(data.log, ["prepare", "unload", "clear"]);
        data.log.clear();
        data.unload_status = OK;
        assert_eq!(reload(&mut data), 1);
        assert_eq!(data.log, ["prepare", "unload", "clear", "close", "open"]);
        data.log.clear();
        data.open_status = OK;
        assert_eq!(reload(&mut data), OK);
        assert_eq!(
            data.log,
            ["prepare", "open", "initialize", "restore", "notify"]
        );
    }
}

#[test]
fn reconcile_extensions_preserves_function_libraries() {
    extern "C" fn first(_: *mut c_void, i: usize) -> bool {
        i == 0
    }
    extern "C" fn exists(_: *mut c_void, i: usize) -> bool {
        i == 1
    }
    extern "C" fn write(ctx: *mut c_void) {
        unsafe {
            (*ctx.cast::<Vec<usize>>()).push(10);
        }
    }
    extern "C" fn remove(ctx: *mut c_void) {
        unsafe {
            (*ctx.cast::<Vec<usize>>()).push(11);
        }
    }
    extern "C" fn apply(ctx: *mut c_void, load: bool, i: usize) -> i32 {
        unsafe {
            (*ctx.cast::<Vec<usize>>()).push(i);
        }
        if load {
            NEEDS_RESTART
        } else {
            OK
        }
    }
    let ops = Changes {
        is_loaded: first,
        is_requested: first,
        library_exists: exists,
        write_list: write,
        remove_list: remove,
        apply,
    };
    let mut log = Vec::<usize>::new();
    let mut reload = false;
    assert!(godot_extension_apply_changes(
        2,
        3,
        std::ptr::from_mut(&mut log).cast(),
        &ops,
        &mut reload
    ));
    assert!(reload);
    assert_eq!(log, [10, 1, 2]);
    log.clear();
    assert!(!godot_extension_apply_changes(
        0,
        0,
        std::ptr::from_mut(&mut log).cast(),
        &ops,
        &mut reload
    ));
    assert!(!reload);
    assert_eq!(log, [11]);
}
