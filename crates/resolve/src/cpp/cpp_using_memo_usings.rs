//! `CppUsingMemo::usings`.

use std::rc::Rc;

use super::cpp_using::CppUsing;
use super::cpp_using_memo::CppUsingMemo;
use super::cpp_usings_in::cpp_usings_in;
use ::resolve_base::context::ResolutionContext;

impl CppUsingMemo {
    /// `cpp_usings_in(file, ctx)`, read on the first ask for `file` and kept.
    pub(super) fn usings(&self, file: &str, ctx: &dyn ResolutionContext) -> Rc<[CppUsing]> {
        if let Some(hit) = self.records.borrow().get(file) {
            return Rc::clone(hit);
        }
        let found: Rc<[CppUsing]> = cpp_usings_in(file, ctx).into();
        self.records.borrow_mut().insert(file.to_owned(), Rc::clone(&found));
        found
    }
}
