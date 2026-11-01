//! `ReferenceResolver::gate_rust_scope`: a bare Rust name reaches only what is in scope.

use super::ReferenceResolver;
use crate::resolve::rust::scope::{is_rust_name_from_std, is_rust_name_in_scope};
use crate::resolve::rust::RustCx;
use crate::resolve::types::{is_inheritance_ref, ResolvedRef, UnresolvedRef};
use crate::shared::Language;

/// Whether `name` is an identifier alone: no path, no receiver.
fn is_bare(name: &str) -> bool {
    name.bytes().next().is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
        && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

impl ReferenceResolver<'_> {
    /// The bare-name half of the fork's `gateRustScope`, applied to every strategy's answer: a bare Rust name reaches
    /// only what is in scope where it is written (`is_rust_name_in_scope`). And a supertype written bare that the file
    /// takes from the standard library (`impl Display for X` under `use std::fmt::Display;`) is std's, never a project
    /// namesake (the Rust branch of the fork's `isBoundToOutOfRepoImport`). Paths and other languages pass.
    pub(super) fn gate_rust_scope(&self, found: Option<ResolvedRef>, r: &UnresolvedRef) -> Option<ResolvedRef> {
        let found = found?;
        if r.language != Language::Rust || !is_bare(&r.reference_name) {
            return Some(found);
        }
        let cx = RustCx { ctx: self.ctx, memo: &self.rust };
        let Some(target) = self.ctx.get_node_by_id(&found.target_node_id) else {
            return Some(found);
        };
        if !is_rust_name_in_scope(&target, r, cx) {
            return None;
        }
        if is_inheritance_ref(r) && is_rust_name_from_std(r, cx) {
            return None;
        }
        Some(found)
    }
}
