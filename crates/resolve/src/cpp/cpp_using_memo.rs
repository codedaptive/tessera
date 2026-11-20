//! `CppUsingMemo`: the lines of each C or C++ file's `using`s, read once for one resolver.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use super::using_lines::using_lines;
use ::resolve_base::context::ResolutionContext;

/// `using_lines` of each file, by path (the fork's per-context `USINGS`, cpp-supertypes.ts:466). A resolver owns one;
/// `clear` drops it, as the fork's `clearCppSupertypeMemos` (:469-473) drops `USINGS`.
#[derive(Default)]
pub(crate) struct CppUsingMemo {
    pub(super) lines: RefCell<HashMap<String, Rc<[usize]>>>,
}

impl CppUsingMemo {
    /// `using_lines(file, ctx)`, read on the first ask for `file` and kept.
    pub(super) fn using_lines(&self, file: &str, ctx: &dyn ResolutionContext) -> Rc<[usize]> {
        if let Some(hit) = self.lines.borrow().get(file) {
            return Rc::clone(hit);
        }
        let found: Rc<[usize]> = using_lines(file, ctx).into();
        self.lines.borrow_mut().insert(file.to_owned(), Rc::clone(&found));
        found
    }

    /// Forgets every file's lines, so the next ask reads the file again.
    pub(crate) fn clear(&mut self) {
        self.lines.get_mut().clear();
    }
}
