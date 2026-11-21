//! `CppUsingMemo::using_lines`.

use std::rc::Rc;

use super::cpp_using_memo::CppUsingMemo;
use super::using_lines::using_lines;
use ::resolve_base::context::ResolutionContext;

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
}
