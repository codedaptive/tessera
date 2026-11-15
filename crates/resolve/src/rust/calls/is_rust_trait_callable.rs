//! `is_rust_trait_callable`: an outside trait's impl is always callable; a project trait's only where it is in scope.

use super::rust_trait_in_scope;
use crate::rust::RustCx;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// Whether a call in `r`'s file can reach `sample`, a method of an impl of `trait_name` (the fork's
/// `isRustTraitCallable`, name-matcher.ts:13225-13227): the name is no Rust trait the project declares (the fork's
/// `isRustProjectNamed` with `RUST_TRAIT_KIND`, :11524-11528), so it is outside and in std's or a dependency's
/// prelude reach, or the project trait is in scope there. The empty name of an unreadable impl header names no
/// project trait, so it is callable.
pub(crate) fn is_rust_trait_callable(
    trait_name: &str,
    r: &UnresolvedRef,
    sample: &Node,
    cx: RustCx,
) -> bool {
    !cx.ctx
        .get_nodes_by_name(trait_name)
        .iter()
        .any(|n| n.language == Language::Rust && n.kind == NodeKind::Trait)
        || rust_trait_in_scope(trait_name, r, sample, cx)
}
