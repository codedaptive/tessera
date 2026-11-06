//! `ReferenceResolver::unresolved_type_member_edges`: edges for the references a run could not resolve.

use super::ReferenceResolver;
use crate::resolve::swift::type_visibility::swift_unresolved_type_member_edges;
use crate::resolve::types::UnresolvedRef;
use crate::shared::Edge;

impl ReferenceResolver<'_> {
    /// The edges a run's final failures still give (the fork's `resolveAndPersist`, on the failures it parks): a Swift
    /// `Type.member()` call whose member is external links the caller to the project type with a `references` edge
    /// (`swift_unresolved_type_member_edges`). Pass `ResolutionResult::unresolved`; the caller persists the edges with
    /// `create_edges`' own.
    pub fn unresolved_type_member_edges(&self, failures: &[UnresolvedRef]) -> Vec<Edge> {
        swift_unresolved_type_member_edges(failures, self.ctx, &self.swift)
    }
}
