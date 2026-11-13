//! `scala_exact_name_filter`: the candidates a Scala reference may keep in exact-name matching.

use super::scala_site::ScalaSite;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::ReferenceKind;

/// Fork `scalaBare` (`name-matcher.ts:14566`): a Scala call by a plain name, `^[A-Za-z_$][\w$]*$` with ASCII `\w`.
fn is_scala_bare_call(r: &UnresolvedRef) -> bool {
    let mut chars = r.reference_name.chars();
    r.language == Language::Scala
        && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        && chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '$')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

/// The Scala branch of the fork's `matchByExactName` filter (`name-matcher.ts:14578`): `None` when it does not apply
/// to `r`, else a predicate that keeps a candidate when it returns true. A bare Scala call keeps only the members in
/// scope where it is written (`ScalaSite::admits`, fork `isScalaMemberInScope`); its site is read once per
/// reference, and only as far as a candidate needs.
pub(crate) fn scala_exact_name_filter<'a>(
    r: &'a UnresolvedRef,
    ctx: &'a dyn ResolutionContext,
) -> Option<Box<dyn Fn(&Node) -> bool + 'a>> {
    if !is_scala_bare_call(r) {
        return None;
    }
    let site = ScalaSite::new(r, ctx);
    Some(Box::new(move |n: &Node| site.admits(n)))
}
