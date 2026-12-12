use super::{owner_type_call_edges, ReferenceResolver};
use crate::swift::type_visibility::swift_type_qualified_call_edges;
use ::resolve_base::types::ResolvedRef;
use ::shared::Edge;

impl ReferenceResolver<'_> {
    pub fn type_qualified_call_edges(&self, resolved: &[ResolvedRef]) -> Vec<Edge> {
        let mut edges = swift_type_qualified_call_edges(resolved, self.ctx, &self.swift);
        edges.extend(owner_type_call_edges(resolved, self.ctx));
        edges
    }
}
