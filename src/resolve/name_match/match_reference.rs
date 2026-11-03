//! `match_reference`: resolve one reference by name.

use super::call_chain::match_dotted_call_chain;
use super::fuzzy::match_fuzzy;
use super::gate_language_match::gate_language_match;
use super::match_by_exact_name::match_by_exact_name;
use super::match_by_qualified_name::match_by_qualified_name;
use super::match_class_method::match_class_method;
use super::method_call::match_method_call;
use crate::resolve::context::ResolutionContext;
use crate::resolve::rust::RustMemo;
use crate::resolve::swift::type_visibility::SwiftMemo;
use crate::resolve::types::{is_inheritance_ref, ResolvedRef, UnresolvedRef};
use crate::shared::Language;

/// The languages whose member calls go through `match_method_call` and whose chained calls through
/// `match_dotted_call_chain`: those whose language branches of the fork's `matchMethodCall` are ported. Every other
/// language keeps `match_class_method` until its feature ports its guards (strategy 3's guess by name, unguarded,
/// would bind a JS `list.push()` to a project's lone `push`).
fn has_receiver_strategies(language: Language) -> bool {
    language == Language::Swift
}

/// The languages that fall to `match_fuzzy` after exact name: those whose filters of the fork's `matchFuzzy` are all
/// ported. Rust waits for its call-shape filters, the rest for their features.
fn has_fuzzy_match(language: Language) -> bool {
    matches!(language, Language::Swift | Language::Objc)
}

/// Rust-exclusive typed receiver and path decisions answer first, including authoritative no-target results.
/// The remaining references try qualified name; for Swift a chained call on a constructed value or
/// a factory's result (`match_dotted_call_chain`) and then a member call through its receiver (`match_method_call`),
/// for the other languages `Receiver.method` through its class (`match_class_method`); then exact name; then, for Swift
/// and Objective-C, the fuzzy last resort (`match_fuzzy`). The first answer is checked against the language boundary.
/// A type never inherits from itself: an `extends`/`implements` result that targets the reference's own node is
/// dropped (the fork looks for another type of that name; that is later work). `swift` is the resolver's Swift memo,
/// which the supertype walk reads extended conformances through; `rust` holds lexical scope, receiver evidence and
/// successful typed-reference marks for the driver's visibility check.
pub fn match_reference(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    rust: &RustMemo,
) -> Option<ResolvedRef> {
    match crate::resolve::rust::calls::match_rust_call(
        r,
        crate::resolve::rust::RustCx { ctx, memo: rust },
    ) {
        crate::resolve::rust::types::RustCallResult::Answer(found) => {
            return gate_language_match(found, r, ctx)
        }
        // The binding's line remains distinct evidence; shared receiver-name fallback is not enabled for Rust.
        crate::resolve::rust::types::RustCallResult::Unread(_binding_line) => {}
        crate::resolve::rust::types::RustCallResult::NotApplicable => {}
    }
    let receivers = has_receiver_strategies(r.language);
    let found = match_by_qualified_name(r, ctx)
        .or_else(|| {
            receivers
                .then(|| match_dotted_call_chain(r, ctx, swift))
                .flatten()
        })
        .or_else(|| {
            if receivers {
                match_method_call(r, ctx, swift)
            } else {
                match_class_method(r, ctx)
            }
        })
        .or_else(|| match_by_exact_name(r, ctx, rust))
        .or_else(|| {
            has_fuzzy_match(r.language)
                .then(|| match_fuzzy(r, ctx))
                .flatten()
        });
    gate_language_match(found, r, ctx)
        .filter(|m| !(m.target_node_id == r.from_node_id && is_inheritance_ref(r)))
}
