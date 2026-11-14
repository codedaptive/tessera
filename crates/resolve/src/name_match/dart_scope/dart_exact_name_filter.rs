//! `dart_exact_name_filter`: the candidates a Dart reference may keep in exact-name matching.

use std::cell::OnceCell;

use super::dart_hierarchy_at::dart_hierarchy_at;
use super::dart_member_depth::dart_member_depth;
use super::is_dart_constructor::is_dart_constructor;
use super::is_dart_member::is_dart_member;
use super::is_dart_type_value::is_dart_type_value;
use super::is_receiver_less_dart_call::is_receiver_less_dart_call;
use crate::name_match::is_plain_identifier;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::ReferenceKind;

/// The name test of fork `dartBare` (`name-matcher.ts:14551`): a call by a plain name (`is_plain_identifier`).
/// Whether it is written without a receiver is read from its line only when a candidate needs it.
fn is_plain_call(r: &UnresolvedRef) -> bool {
    r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && is_plain_identifier(&r.reference_name)
}

/// The Dart member branches of the fork's `matchByExactName` filter (`name-matcher.ts:14596-14602`): `None` for a
/// reference in another language, else a predicate that keeps a candidate when it returns true. Every Dart reference
/// drops a named constructor (`is_dart_constructor`, 14601: Dart reaches one only through its class). A receiver-less
/// bare call (`dartBare`, 14551) also drops a type member (`is_dart_member`, 14596) and a value a type holds
/// (`is_dart_type_value`, 14602) whose owner is not in the hierarchy around the call (`dart_member_depth`: outside
/// any class, no member at all). The call's line and that hierarchy are read at most once per reference, and only
/// when such a candidate asks; a candidate's declaration file is read through `memo`, once per resolver.
pub(crate) fn dart_exact_name_filter<'a>(
    r: &'a UnresolvedRef,
    ctx: &'a dyn ResolutionContext,
    memo: &'a ExactNameMemo,
) -> Option<Box<dyn Fn(&Node) -> bool + 'a>> {
    if r.language != Language::Dart {
        return None;
    }
    let plain_call = is_plain_call(r);
    let receiver_less = OnceCell::new();
    let hierarchy = OnceCell::new();
    Some(Box::new(move |n: &Node| {
        let out_of_scope = || {
            *receiver_less.get_or_init(|| is_receiver_less_dart_call(r, ctx))
                && dart_member_depth(n, hierarchy.get_or_init(|| dart_hierarchy_at(r, ctx)), ctx).is_none()
        };
        let scoped = plain_call && (is_dart_member(n) || is_dart_type_value(n));
        !(scoped && out_of_scope()) && !is_dart_constructor(n, ctx, memo)
    }))
}
