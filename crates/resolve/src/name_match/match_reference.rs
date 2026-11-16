//! `match_reference`: resolve one reference by name.

use super::bare_call_receiver::bare_call_receiver;
use super::exact_name_filters::is_js_family;
use super::is_collapsed_self_recursion::is_collapsed_self_recursion;
use super::exact_name_memo::ExactNameMemo;
use super::call_chain::{match_dotted_call_chain, match_scoped_call_chain};
use super::fuzzy::match_fuzzy;
use super::gate_language_match::gate_language_match;
use super::match_by_exact_name::match_by_exact_name;
use super::match_by_qualified_name::match_by_qualified_name;
use super::match_class_method::match_class_method;
use super::is_browser_host_global::is_browser_host_global;
use super::method_call::{match_method_call, split_method_ref, typed_receiver_call};
use super::other_supertype_named::other_supertype_named;
use super::ts_this_field::{match_ts_this_field_call, ts_this_field_parts};
use ::resolve_base::context::ResolutionContext;
use crate::rust::calls::match_rust_call;
use crate::rust::types::RustCallResult;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::types::is_inheritance_ref;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

fn match_chain(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
) -> Option<ResolvedRef> {
    match r.language {
        Language::Rust => match_scoped_call_chain(r, ctx, swift),
        Language::Swift => match_dotted_call_chain(r, ctx, swift),
        _ => None,
    }
}

/// The receiver step. Swift and Rust, whose exclusive receiver guards are ported, take `match_method_call` with its
/// receiver-name guesses. TypeScript, JavaScript, TSX and JSX take only its typed-receiver step (fork
/// `matchMethodCall`): a dotted call on a browser host object the file neither binds nor imports takes no receiver
/// match (:24479); a dotted receiver typed by its declaration decides when it can (`typed_receiver_call`), a no-target
/// included; otherwise `match_class_method`. Other languages take `match_class_method`.
fn match_receiver(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    rust_binding_line: Option<usize>,
) -> Option<ResolvedRef> {
    match r.language {
        Language::Swift | Language::Rust => match_method_call(r, ctx, swift, rust_binding_line),
        Language::Typescript | Language::Javascript | Language::Tsx | Language::Jsx => {
            match js_typed_receiver(r, ctx, swift) {
                Some(answer) => answer,
                None => match_class_method(r, ctx),
            }
        }
        _ => match_class_method(r, ctx),
    }
}

/// A JS-family dotted call's decided answer: `Some(None)` for a browser host global's call, else what
/// `typed_receiver_call` decides; `None` leaves the call open.
fn js_typed_receiver(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
) -> Option<Option<ResolvedRef>> {
    let (receiver, method, dotted) = split_method_ref(&r.reference_name)?;
    if !dotted {
        return None;
    }
    if r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && is_browser_host_global(receiver, r, ctx) {
        return Some(None);
    }
    typed_receiver_call(receiver, method, r, ctx, swift, None)
}

/// Only languages with their complete fuzzy candidate filters ported may take the unique-name last resort.
fn has_fuzzy_match(language: Language) -> bool {
    matches!(language, Language::Swift | Language::Objc | Language::Rust)
}

/// A match on the caller itself for a call recorded by its bare name but written on something other than the
/// caller's own object (fork `isCollapsedNonRecursion`, `name-matcher.ts:4423-4427`, applied at :32275). In the JS
/// family a single `this.<field>` link whose field the caller's class declares with its own type is recursion and
/// keeps the caller (`is_collapsed_self_recursion`, :4429-4445, gate :4426); a JS `self` the file uses only as the
/// global object is another receiver (`globalThis.self`, :4352).
fn is_collapsed_self_target(found: &ResolvedRef, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    found.target_node_id == r.from_node_id
        && bare_call_receiver(r, ctx).is_some_and(|written| {
            written.receiver != "self"
                && !(is_js_family(r.language) && is_collapsed_self_recursion(&written.links, r, ctx))
        })
}

/// Rust-exclusive decisions answer first, including authoritative no-targets; unread binding lines remain evidence for
/// shared inference. Then qualified name, Rust scoped or Swift dotted chain, receiver (`match_receiver`; a JS-family
/// typed receiver's no-target still lets exact name run), exact name, and (Swift, Objective-C, Rust) fuzzy. Rust never
/// takes Swift's dotted-chain construction strategy. A TypeScript, JavaScript, TSX or JSX call named
/// `this.<field>.<method>`, `this.#<field>.<method>` or `this.<field>[].<method>` takes, after qualified name, only the
/// method on the type the caller's class declares the field with (`match_ts_this_field_call`, fork
/// `name-matcher.ts:24448-24459,24961-24974`): no receiver, exact-name or fuzzy match follows, so a field call the port
/// cannot read (the private and element shapes among them) has no edge. All shared answers cross the language gate.
/// After the gate, a call that matched its own caller is refused when it is written on another receiver
/// (`BGTaskScheduler.shared.register()` inside `register()`, `self.cache.lock().unwrap().clear()` inside `clear()`),
/// Rust-exclusive answers included; bare and `self.` recursion keep the caller, and in the JS family so does
/// `this.<field>.` where the field is typed as the caller's class. On the shared path a self-inheritance match falls
/// back to a unique eligible namesake, filtered by any written qualifier and preferred by same file, then by
/// conformance kind for implements; it scores 0.8 as qualified-name.
/// The resolver memos retain scope, typed visibility and the files exact-name matching reads (`exact`).
pub fn match_reference(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    rust: &RustMemo,
    exact: &ExactNameMemo,
) -> Option<ResolvedRef> {
    let rust_binding_line = match match_rust_call(r, RustCx { ctx, memo: rust }) {
        RustCallResult::Answer(found) => {
            return gate_language_match(found, r, ctx).filter(|f| !is_collapsed_self_target(f, r, ctx));
        }
        RustCallResult::Unread(line) => Some(line),
        RustCallResult::NotApplicable => None,
    };
    let found = match_by_qualified_name(r, ctx).or_else(|| match_chain(r, ctx, swift));
    // Fork `name-matcher.ts:24448-24459,24961-24974`: a JS-family `this` field call has the field's type or nothing.
    let found = match ts_this_field_parts(&r.reference_name, r.language) {
        Some((field, method)) => found.or_else(|| match_ts_this_field_call(field, method, r, ctx)),
        None => found
            .or_else(|| match_receiver(r, ctx, swift, rust_binding_line))
            .or_else(|| match_by_exact_name(r, ctx, rust, exact))
            .or_else(|| {
                has_fuzzy_match(r.language)
                    .then(|| match_fuzzy(r, ctx, rust))
                    .flatten()
            }),
    };
    // Fork `name-matcher.ts:32270-32275`: the language gate, then the collapsed non-recursion refusal.
    let found = gate_language_match(found, r, ctx).filter(|f| !is_collapsed_self_target(f, r, ctx))?;
    if found.target_node_id == r.from_node_id && is_inheritance_ref(r) {
        return other_supertype_named(r, ctx);
    }
    Some(found)
}
