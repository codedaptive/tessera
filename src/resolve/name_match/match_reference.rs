//! `match_reference`: resolve one reference by name.

use super::gate_language_match::gate_language_match;
use super::match_by_exact_name::match_by_exact_name;
use super::match_by_qualified_name::match_by_qualified_name;
use super::match_class_method::match_class_method;
use crate::resolve::context::ResolutionContext;
use crate::resolve::types::{is_inheritance_ref, ResolvedRef, UnresolvedRef};

/// Tries qualified name, then `Receiver.method` through its class, then exact name; the first answer is checked
/// against the language boundary. A type never inherits from itself: an `extends`/`implements` result that targets
/// the reference's own node is dropped (the fork looks for another type of that name; that is later work).
pub fn match_reference(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    let found = match_by_qualified_name(r, ctx)
        .or_else(|| match_class_method(r, ctx))
        .or_else(|| match_by_exact_name(r, ctx));
    gate_language_match(found, r, ctx)
        .filter(|m| !(m.target_node_id == r.from_node_id && is_inheritance_ref(r)))
}
