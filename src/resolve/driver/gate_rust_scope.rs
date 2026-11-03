//! `ReferenceResolver::gate_rust_scope`: a bare Rust name reaches only what is in scope.

use super::ReferenceResolver;
use crate::resolve::rust::scope::{is_rust_name_from_std, is_rust_name_in_scope};
use crate::resolve::rust::RustCx;
use crate::resolve::types::{is_inheritance_ref, ResolvedRef, UnresolvedRef};
use crate::shared::Language;

/// Whether `name` is an identifier alone: no path, no receiver.
fn is_bare(name: &str) -> bool {
    name.bytes()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
        && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

impl ReferenceResolver<'_> {
    /// Every Rust answer obeys bare-name scope; a std supertype cannot name a project namesake.
    /// Calls also obey outside-type path reachability and std foreign-impl callability, however written
    /// (fork `gateRustScope`). Other languages pass unchanged.
    pub(super) fn gate_rust_scope(
        &self,
        found: Option<ResolvedRef>,
        r: &UnresolvedRef,
    ) -> Option<ResolvedRef> {
        let found = found?;
        if r.language != Language::Rust {
            return Some(found);
        }
        let cx = RustCx {
            ctx: self.ctx,
            memo: &self.rust,
        };
        let Some(target) = self.ctx.get_node_by_id(&found.target_node_id) else {
            return Some(found);
        };
        if is_bare(&r.reference_name) && !is_rust_name_in_scope(&target, r, cx) {
            return None;
        }
        if is_inheritance_ref(r) && is_rust_name_from_std(r, cx) {
            return None;
        }
        if r.reference_kind == crate::shared::ReferenceKind::Edge(crate::shared::EdgeKind::Calls) {
            if !crate::resolve::rust::paths::is_rust_path_call_reachable(&target, r, cx)
                || !crate::resolve::rust::calls::is_rust_foreign_impl_callable(&target, r, cx)
            {
                return None;
            }
        }
        Some(found)
    }
}
