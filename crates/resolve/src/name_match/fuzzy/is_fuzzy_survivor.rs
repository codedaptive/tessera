//! `is_fuzzy_survivor`: whether the fuzzy matcher's one survivor may be taken.

use ::resolve_base::context::ResolutionContext;
use crate::driver::go::GoMemo;
use crate::name_match::exact_name_filters::is_cross_file_reachable;
use crate::name_match::ExactNameMemo;
use crate::name_match::visibility::is_lexically_reachable;
use crate::name_match::visibility::is_visible_across_files;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;

/// Whether `only`, the one candidate left on the fuzzy path, may answer `r`: the reference's file can name it
/// (`is_visible_across_files`, reading Go package clauses through the caller's `go` memo; `is_cross_file_reachable`,
/// read through the caller's `exact` memo, fork name-matcher.ts:32193) and its scope reaches it
/// (`is_lexically_reachable`). These checks sit on the one survivor, never on the candidate set: dropping an
/// unreachable namesake from a crowd would leave a lone guess and hand it every call of the name (vite's `resolve`,
/// #1709).
pub(super) fn is_fuzzy_survivor(
    only: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    exact: &ExactNameMemo,
    go: &GoMemo,
) -> bool {
    is_visible_across_files(only, r, ctx, go)
        && is_cross_file_reachable(only, r, ctx, exact)
        && is_lexically_reachable(only, r, ctx)
}
