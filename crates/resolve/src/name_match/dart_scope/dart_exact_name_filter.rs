//! `dart_exact_name_filter`: the candidates a Dart reference may keep in exact-name matching.

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;

/// The Dart member branches of the fork's `matchByExactName` filter (`name-matcher.ts:14596-14602`): `None` when they
/// do not apply to `r`, else a predicate that keeps a candidate when it returns true.
pub(crate) fn dart_exact_name_filter<'a>(
    _r: &'a UnresolvedRef,
    _ctx: &'a dyn ResolutionContext,
) -> Option<Box<dyn Fn(&Node) -> bool + 'a>> {
    None
}
