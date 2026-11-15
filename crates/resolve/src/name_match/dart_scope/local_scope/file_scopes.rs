//! `file_scopes`: a Dart file's bindings, read once per resolver.

use std::sync::{Arc, PoisonError};

use super::dart_file_scopes::DartFileScopes;
use super::read_scopes::read_scopes;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;

/// The parameters and locals the Dart file at `path` binds, `None` when it cannot be read (fork `fileScopes`,
/// `dart-local-scope.ts:108-120`). Kept in `memo.dart` for the memo's life (the fork's per-context `memos`, `:43`);
/// the text comes through `memo.file`, which keeps its own lock, so the scope memo's lock is not held across it.
pub(super) fn file_scopes(path: &str, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> Option<Arc<DartFileScopes>> {
    if let Some(known) = memo.dart.local_scopes.lock().unwrap_or_else(PoisonError::into_inner).get(path) {
        return known.clone();
    }
    let scopes = memo.file(ctx, path).map(|file| Arc::new(read_scopes(&file.text)));
    memo.dart.local_scopes.lock().unwrap_or_else(PoisonError::into_inner).insert(path.to_owned(), scopes.clone());
    scopes
}
