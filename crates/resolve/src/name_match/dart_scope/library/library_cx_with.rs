//! `LibraryCx::with`.

use std::sync::PoisonError;

use super::library_cx::LibraryCx;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;

impl LibraryCx<'_> {
    /// Answer one question with `f`, holding the resolver's Dart library memos (`exact.dart`) for its length.
    pub(crate) fn with<T>(
        ctx: &dyn ResolutionContext,
        exact: &ExactNameMemo,
        f: impl FnOnce(&mut LibraryCx<'_>) -> T,
    ) -> T {
        let mut memo = exact.dart.libraries.lock().unwrap_or_else(PoisonError::into_inner);
        f(&mut LibraryCx { ctx, files: exact, memo: &mut memo })
    }
}
