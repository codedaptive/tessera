//! `fits_bare_python_call`: whether a bare Python call can mean a candidate.

use super::super::ExactNameMemo;
use super::is_fixture_in_reach;
use super::is_python_locally_bound;
use super::is_python_name_imported_from_outside;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;
use ::shared::NodeKind;

/// Whether `r`, a bare Python call (`is_bare_python_call`), can mean `n` (the bare branch of fork
/// `fitsPythonCallShape`, `name-matcher.ts:4661-4669`), in this order:
/// - a method never (`4663`): Python has no implicit `self`;
/// - a node of `r`'s own file always (`4664`);
/// - nothing else when `r`'s file takes the name `from` a module outside the project (`4666`,
///   `is_python_name_imported_from_outside`): `render()` after `from django.shortcuts import render`;
/// - else a pytest fixture in reach of `r`'s file (`is_fixture_in_reach`), which a test takes as a parameter of its
///   name, or any node when `r`'s function or module does not bind the name above `r` (`4669`,
///   `is_python_locally_bound`): `view(request)` after `view = UserView.as_view()` is the local.
pub(crate) fn fits_bare_python_call(
    n: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> bool {
    if n.kind == NodeKind::Method {
        return false;
    }
    if n.file_path == r.file_path {
        return true;
    }
    if is_python_name_imported_from_outside(r, ctx, memo) {
        return false;
    }
    is_fixture_in_reach(n, &r.file_path, ctx, memo) || !is_python_locally_bound(r, ctx, memo)
}
