//! `match_method_call`: a member call resolved through its receiver.

use super::capitalized_receiver_strategy::capitalized_receiver_strategy;
use super::class_receiver_strategy::class_receiver_strategy;
use super::method_name_strategy::method_name_strategy;
use super::names_external_type::names_external_type;
use super::split_method_ref::split_method_ref;
use super::typed_receiver_call::typed_receiver_call;
use crate::resolve::context::ResolutionContext;
use crate::resolve::swift::type_visibility::SwiftMemo;
use crate::resolve::types::{same_language_family, ResolvedRef, UnresolvedRef};

/// A `receiver.method` or `Class::method` call (fork `matchMethodCall`), in the fork's order: a dotted receiver typed
/// by its declaration (`typed_receiver_call`) decides when it can; then a receiver naming a class
/// (`class_receiver_strategy`); a receiver written as a type the project has nothing of (`JSONDecoder.decode`) stops
/// here with no edge; then a receiver named after a class (`capitalized_receiver_strategy`); then a guess by the
/// method's name (`method_name_strategy`).
///
/// The fork's language branches (JS/TS fields, browser globals and imports, Go packages and field chains, Rust `self`,
/// typed receivers and paths, C++ declarations and namespaces, Java, Kotlin, Python, PHP, Dart, Scala, VB.NET, C#)
/// come with those languages; the caller asks this for Swift only.
pub(crate) fn match_method_call(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
) -> Option<ResolvedRef> {
    let (receiver, method, dotted) = split_method_ref(&r.reference_name)?;
    if dotted {
        if let Some(decided) = typed_receiver_call(receiver, method, r, ctx, swift) {
            return decided;
        }
    }
    if let Some(found) = class_receiver_strategy(receiver, method, r, ctx) {
        return Some(found);
    }
    if names_external_type(receiver, r.language)
        && !ctx
            .get_nodes_by_name(receiver)
            .iter()
            .any(|n| same_language_family(n.language, r.language))
    {
        return None;
    }
    capitalized_receiver_strategy(receiver, method, r, ctx)
        .or_else(|| method_name_strategy(receiver, method, r, ctx))
}
