//! `JsImportResolver::resolve_c_include`: a C or C++ `#include` linked to the file it includes (fork
//! `resolveViaImport`'s include branch, import-resolver.ts:3200-3239).

use super::js_import_resolver::JsImportResolver;
use crate::context::ResolutionContext;
use crate::paths::{dir_of, join_path};
use crate::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{Node, NodeKind};

/// A quoted include found beside the including file.
const SIBLING_CONFIDENCE: f64 = 0.92;
/// An include found through the import path resolver (relative, aliased or an include directory).
const RESOLVED_CONFIDENCE: f64 = 0.9;

/// The file node of `path`, looked up by its basename as the fork does.
fn file_node_at(path: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    let basename = path.rsplit('/').next().unwrap_or(path);
    ctx.get_nodes_by_name(basename)
        .into_iter()
        .find(|n| n.kind == NodeKind::File && n.file_path == path)
}

impl JsImportResolver {
    /// The file a C or C++ `imports` reference (an `#include` path) names, as a file-to-file link. A header beside the
    /// including file comes first, as a quoted include is searched (0.92): it keeps a same-named header elsewhere, on
    /// another platform or in an include directory, from taking the local one's dependents. Else the path resolves as
    /// `resolve_import_path` reads it (0.9). `None` when the file found has no file node, or nothing is found.
    pub(super) fn resolve_c_include(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        let sibling = join_path(dir_of(&r.file_path), &r.reference_name);
        if let Some(node) = file_node_at(&sibling, ctx) {
            return Some(ResolvedRef::new(r, &node.id, SIBLING_CONFIDENCE, ResolvedBy::Import));
        }
        let resolved = self.resolve_path(ctx, &r.reference_name, &r.file_path, r.language)?;
        let node = file_node_at(&resolved, ctx)?;
        Some(ResolvedRef::new(r, &node.id, RESOLVED_CONFIDENCE, ResolvedBy::Import))
    }
}
