//! `match_dotted_call_chain`: a call on what a constructor or a factory call returns.

use super::constructs_via_bare_call::constructs_via_bare_call;
use super::lookup_callee_return_type::lookup_callee_return_type;
use super::split_chain_call::split_chain_call;
use crate::name_match::method_on_type::resolve_method_on_type;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;

/// The confidence of a method resolved on an Objective-C class-message factory's receiver class: the type is a guess
/// from the `instancetype` convention, not declared, so it sits below the 0.85 of a declared return type (the fork's
/// value).
const OBJC_FACTORY_RECEIVER_CONFIDENCE: f64 = 0.8;

/// A dotted chained call, `inner().method` (fork `matchDottedCallChain`, #645/#608): the receiver's type is the
/// class a bare capitalized `Foo()` constructs (where `constructs_via_bare_call`), or the return type
/// `Receiver.factory` declares (`lookup_callee_return_type`); the method is then looked up on that type
/// (`resolve_method_on_type`, 0.85, instance-method), so on these paths a wrong type gives no edge, never a
/// namesake's. A declared return type that lacks the method gives nothing, with no fallback. A lowercase bare inner
/// (`factory().m`) has no type to read: nothing.
///
/// An Objective-C class-message factory (`[[X alloc] init]`, encoded `X.alloc().init`; also `[X new]`,
/// `[X sharedFoo]`) with no recorded return type (`instancetype`, `id`, or a type not captured) is guessed to return
/// its receiver class `X`: when `X` is capitalized, the method is looked up on `X` and its supertypes at 0.8. The
/// method must exist there, but it can bind where the factory really returns another type (`+ (id<Foo>)makeFoo`).
///
/// The fork's Go (bare package factory), Dart (generic factory) and Pascal (constructor without a return type)
/// branches come with those languages. The caller (`match_chain`) asks this for Swift only until the Objective-C
/// route is wired.
pub(crate) fn match_dotted_call_chain(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
) -> Option<ResolvedRef> {
    let (inner, method) = split_chain_call(&r.reference_name)?;
    let on = |type_name: &str| {
        resolve_method_on_type(
            type_name,
            method,
            r,
            ctx,
            swift,
            0.85,
            ResolvedBy::InstanceMethod,
        )
    };
    let last_dot = inner.rfind('.').filter(|&i| i > 0);
    let Some(dot) = last_dot else {
        let capitalized = inner.starts_with(|c: char| c.is_ascii_uppercase());
        return (constructs_via_bare_call(r.language) && capitalized)
            .then(|| on(inner))
            .flatten();
    };
    let factory_class = inner[..dot].rsplit('.').next().unwrap_or("");
    let factory_method = &inner[dot + 1..];
    if factory_class.is_empty() || factory_method.is_empty() {
        return None;
    }
    if let Some(ret) =
        lookup_callee_return_type(&format!("{factory_class}::{factory_method}"), r, ctx)
    {
        return on(&ret);
    }
    if r.language != Language::Objc || !factory_class.starts_with(|c: char| c.is_ascii_uppercase())
    {
        return None;
    }
    resolve_method_on_type(
        factory_class,
        method,
        r,
        ctx,
        swift,
        OBJC_FACTORY_RECEIVER_CONFIDENCE,
        ResolvedBy::InstanceMethod,
    )
}
