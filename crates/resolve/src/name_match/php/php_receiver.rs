//! `php_receiver`: the receiver step of a PHP reference's name match.

use super::super::method_call::split_method_ref;
use super::php_receiver_guesses::php_receiver_guesses;
use super::php_this_property_call::php_this_property_call;
use super::php_typed_receiver::php_typed_receiver;
use crate::name_match::ExactNameMemo;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;

/// The fork's `matchMethodCall` for a PHP reference (name-matcher.ts:24374-25546). A `this->prop.method` name takes
/// `php_this_property_call` alone (:24428-24446): its answer, an edge or none, ends the step. Any other name
/// `split_method_ref` does not split (`this->a->b.m`) takes none. A dotted call (`receiver.method`) takes the typed
/// step (`php_typed_receiver`), whose decided answer ends the step; else, as a `Class::method` call does, the guesses
/// (`php_receiver_guesses`), told whether the typed step found the receiver's type declared (never for `::`).
pub(crate) fn php_receiver(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    exact: &ExactNameMemo,
    swift: &SwiftMemo,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    if let Some(answer) = php_this_property_call(r, ctx, swift) {
        return answer;
    }
    let (receiver, method, dotted) = split_method_ref(&r.reference_name)?;
    let declared = if dotted {
        match php_typed_receiver(receiver, method, r, ctx, swift) {
            (Some(answer), _) => return answer,
            (None, declared) => declared,
        }
    } else {
        false
    };
    php_receiver_guesses(receiver, method, declared, r, ctx, exact, imports)
}
