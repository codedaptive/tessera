//! `resolve_razor_using`: a Razor simple name through its file's `@using` namespaces.

use super::razor_usings::razor_usings;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::Language;
use ::shared::Node;

/// For a Razor reference by a name with no `.` or `::`, the one node whose qualified name is `<ns>::<name>` over the
/// file's `@using` namespaces (`razor_usings`), at 0.9 by import (fork `resolveRazorUsing`, index.ts:3938-3955):
/// `CatalogBrand` with `@using BlazorShared.Models` is `BlazorShared.Models::CatalogBrand`, not a namesake in another
/// namespace. No node, or more than one, leaves the name to the later steps.
pub(crate) fn resolve_razor_using(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    let name = &r.reference_name;
    if r.language != Language::Razor || name.contains('.') || name.contains("::") {
        return None;
    }
    let mut found: Vec<Node> = Vec::new();
    for namespace in razor_usings(&r.file_path, ctx) {
        for candidate in ctx.get_nodes_by_qualified_name(&format!("{namespace}::{name}")) {
            if !found.iter().any(|f| f.id == candidate.id) {
                found.push(candidate);
            }
        }
    }
    match found.as_slice() {
        [only] => Some(ResolvedRef::new(r, &only.id, 0.9, ResolvedBy::Import)),
        _ => None,
    }
}
