//! `csharp_receiver_guesses`: a C# member call no typed receiver decided, guessed from the receiver's and method's
//! names.

use super::csharp_using_alias::csharp_using_alias;
use crate::name_match::method_call::{
    capitalized_receiver_strategy, class_receiver_strategy, keeps_type_receiver_open, method_name_strategy,
    names_external_type,
};
use crate::name_match::resolve_method_on_type;
use crate::name_match::ExactNameMemo;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::same_language_family;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;

/// The keyword types a C# receiver may be written as (`string.Equals(…)`, `object.ReferenceEquals(…)`; fork
/// name-matcher.ts:25227).
const KEYWORD_TYPES: [&str; 15] = [
    "string", "object", "int", "long", "short", "byte", "bool", "char", "double", "float", "decimal", "uint", "ulong",
    "ushort", "sbyte",
];

/// The fork's `matchMethodCall` after its typed step as it runs for C# (name-matcher.ts:25106-25542), in its order: a
/// receiver naming a class (`class_receiver_strategy`, :25106-25175); a receiver the calling file aliases with
/// `using A = Some.Type;` (`csharp_using_alias`, :25206-25209) is that type, whose method answers alone (0.9,
/// instance-method), an edge or none; a receiver written as an outside type stops here unless a same-family type of
/// that name keeps it open (`names_external_type`, `keeps_type_receiver_open`, :25214-25220); so does a keyword type
/// (:25227-25229); a receiver named after a class (`capitalized_receiver_strategy`, :25242-25294), skipped when
/// `declared`, the receiver being a local of a built-in type (`declaredReceiver`, :24833, :25245); then a guess by the
/// method's name (`method_name_strategy`, :25314-25542).
pub(crate) fn csharp_receiver_guesses(
    receiver: &str,
    method: &str,
    declared: bool,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    exact: &ExactNameMemo,
    swift: &SwiftMemo,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    if let Some(found) = class_receiver_strategy(receiver, method, r, ctx, exact) {
        return Some(found);
    }
    if let Some(aliased) = csharp_using_alias(receiver, r, ctx, exact) {
        return resolve_method_on_type(&aliased, method, r, ctx, swift, 0.9, ResolvedBy::InstanceMethod);
    }
    if names_external_type(receiver, r.language)
        && !ctx.get_nodes_by_name(receiver).iter().any(|n| {
            same_language_family(n.language, r.language) && keeps_type_receiver_open(n.kind, r.language)
        })
    {
        return None;
    }
    if KEYWORD_TYPES.contains(&receiver) {
        return None;
    }
    let capitalized = if declared { None } else { capitalized_receiver_strategy(receiver, method, r, ctx, exact) };
    capitalized.or_else(|| method_name_strategy(receiver, method, r, ctx, exact, imports))
}
