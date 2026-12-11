//! A test-only seam on the reader memos: it runs after a memo's build and before its insert. Test support: its setter
//! and its runner share one thread-local cell, so the pair lives in one file.

use std::cell::RefCell;

thread_local! {
    static HOOK: RefCell<Option<Box<dyn FnMut()>>> = const { RefCell::new(None) };
}

/// Set this thread's hook, or clear it with None. Every other thread keeps its own.
pub(in crate::database) fn set_memo_build_hook(hook: Option<Box<dyn FnMut()>>) {
    HOOK.with(|cell| *cell.borrow_mut() = hook);
}

/// Run this thread's hook, if one is set. The hook is taken out of its cell while it runs, so a hook that calls
/// back into store code finds no hook instead of a borrowed cell. It goes back afterwards unless another hook was
/// set meanwhile; clearing it from inside the hook does not stick.
pub(in crate::database) fn run_memo_build_hook() {
    let Some(mut hook) = HOOK.with(|cell| cell.borrow_mut().take()) else {
        return;
    };
    hook();
    HOOK.with(|cell| {
        cell.borrow_mut().get_or_insert(hook);
    });
}
