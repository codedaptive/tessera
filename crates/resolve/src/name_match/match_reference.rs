//! `match_reference`: resolve one reference by name.

use super::call_chain::{match_dotted_call_chain, match_scoped_call_chain};
use super::fuzzy::match_fuzzy;
use super::gate_language_match::gate_language_match;
use super::match_by_exact_name::match_by_exact_name;
use super::match_by_qualified_name::match_by_qualified_name;
use super::match_class_method::match_class_method;
use super::method_call::match_method_call;
use super::other_supertype_named::other_supertype_named;
use ::resolve_base::context::ResolutionContext;
use crate::rust::calls::match_rust_call;
use crate::rust::types::RustCallResult;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::types::is_inheritance_ref;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;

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

/// Only languages with their exclusive receiver guards ported may use shared receiver-name guesses.
fn match_receiver(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    rust_binding_line: Option<usize>,
) -> Option<ResolvedRef> {
    match r.language {
        Language::Swift | Language::Rust => match_method_call(r, ctx, swift, rust_binding_line),
        _ => match_class_method(r, ctx),
    }
}

/// Only languages with their complete fuzzy candidate filters ported may take the unique-name last resort.
fn has_fuzzy_match(language: Language) -> bool {
    matches!(language, Language::Swift | Language::Objc | Language::Rust)
}

/// Rust-exclusive decisions answer first, including authoritative no-targets; unread binding lines remain evidence
/// for shared inference. Then qualified name, Rust scoped or Swift dotted chain, receiver, exact name, and (Swift,
/// Objective-C, Rust) fuzzy. Rust never takes Swift's dotted-chain construction strategy. All shared answers cross
/// the language gate. A self-inheritance match falls back to a unique eligible namesake, filtered by any written
/// qualifier and preferred by same file, then by conformance kind for implements; it scores 0.8 as qualified-name.
/// The resolver memos retain scope and typed visibility.
pub fn match_reference(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    rust: &RustMemo,
) -> Option<ResolvedRef> {
    let rust_binding_line = match match_rust_call(r, RustCx { ctx, memo: rust }) {
        RustCallResult::Answer(found) => return gate_language_match(found, r, ctx),
        RustCallResult::Unread(line) => Some(line),
        RustCallResult::NotApplicable => None,
    };
    let found = match_by_qualified_name(r, ctx)
        .or_else(|| match_chain(r, ctx, swift))
        .or_else(|| match_receiver(r, ctx, swift, rust_binding_line))
        .or_else(|| match_by_exact_name(r, ctx, rust))
        .or_else(|| {
            has_fuzzy_match(r.language)
                .then(|| match_fuzzy(r, ctx, rust))
                .flatten()
        });
    let found = gate_language_match(found, r, ctx)?;
    if found.target_node_id == r.from_node_id && is_inheritance_ref(r) {
        return other_supertype_named(r, ctx);
    }
    Some(found)
}
