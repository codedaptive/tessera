//! `pascal_source_files`: the project's Pascal source files.

use ::resolve_base::context::ResolutionContext;

use super::{is_pascal_source, PascalMemo};

/// The indexed files that are Pascal sources (see `is_pascal_source`), in the context's order, read once per run
/// (the fork's `projectFiles().pascal`, pascal-scope.ts:952-968).
pub(super) fn pascal_source_files<'m>(ctx: &dyn ResolutionContext, memo: &'m PascalMemo) -> &'m [String] {
    memo.source_files
        .get_or_init(|| ctx.get_all_files().into_iter().filter(|f| is_pascal_source(f)).collect())
}
