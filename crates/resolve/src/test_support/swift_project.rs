//! A Swift project for unit tests (real files through the kernel extractor, supertype edges recorded), and a lookup of
//! its declarations by line.

use ::source_files::detect_language;
use ::extract::extract_file;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use crate::driver::ReferenceResolver;
use ::shared::EdgeKind;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

/// A `MemoryContext` holding every file and the nodes the kernel extracts from it, with the `extends` / `implements`
/// edges resolved and recorded (and the unresolved ones parked), as a store does before the other references resolve.
pub(crate) fn swift_project(files: &[(&str, &str)]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    let mut refs = Vec::new();
    for (path, content) in files {
        let language = detect_language(path, Some(content), None, None);
        let found = extract_file(path, content, language)
            .unwrap_or_else(|e| panic!("extracting {path}: {e:?}"));
        ctx.add_file(path, content);
        for n in found.nodes {
            ctx.add_node(n);
        }
        refs.extend(found.unresolved_references.into_iter().filter(|r| {
            matches!(
                r.reference_kind,
                ReferenceKind::Edge(EdgeKind::Extends | EdgeKind::Implements)
            )
        }));
    }
    let resolver = ReferenceResolver::new(&ctx);
    let done = resolver.resolve_all(&refs);
    let made = resolver.create_edges(&done.resolved);
    for e in &made {
        ctx.record_supertype(&e.source, &e.target);
    }
    for r in &done.unresolved {
        ctx.record_unresolved_supertype(&r.from_node_id, &r.reference_name);
    }
    ctx
}

/// The declaration starting at `line` of `file` (file and import nodes skipped), or a panic naming the line.
pub(crate) fn node_at(ctx: &MemoryContext, file: &str, line: u32) -> Node {
    ctx.get_nodes_in_file(file)
        .into_iter()
        .find(|n| n.start_line == line && !matches!(n.kind, NodeKind::File | NodeKind::Import))
        .unwrap_or_else(|| panic!("{file}:{line}: {:?}", ctx.get_nodes_in_file(file)))
}
