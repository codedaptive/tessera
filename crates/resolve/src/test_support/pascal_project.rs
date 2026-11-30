//! Pascal source and form fixtures extracted through the production language route.

use crate::driver::ReferenceResolver;
use ::resolve_base::context::MemoryContext;
use ::shared::{EdgeKind, Language, ReferenceKind, UnresolvedReference};

pub(crate) fn pascal_project(files: &[(&str, &str)]) -> (MemoryContext, Vec<UnresolvedReference>) {
    let mut ctx = MemoryContext::default();
    let mut refs = Vec::new();
    for (path, content) in files {
        let found = ::extract::extract_language_source(path, content, Language::Pascal)
            .unwrap_or_else(|e| panic!("extracting {path}: {e:?}"));
        ctx.add_file(path, content);
        for node in found.nodes {
            ctx.add_node(node);
        }
        refs.extend(found.unresolved_references);
    }
    let supertypes: Vec<_> = refs.iter().filter(|r| matches!(r.reference_kind,
        ReferenceKind::Edge(EdgeKind::Extends | EdgeKind::Implements))).cloned().collect();
    let resolver = ReferenceResolver::new(&ctx);
    let done = resolver.resolve_all(&supertypes);
    for edge in resolver.create_edges(&done.resolved) {
        ctx.record_supertype(&edge.source, &edge.target);
    }
    for r in &done.unresolved {
        ctx.record_unresolved_supertype(&r.from_node_id, &r.reference_name);
    }
    (ctx, refs)
}
