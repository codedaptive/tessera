//! `JsImportResolver::resolve_python_module_import`: a Python module import to the module's file node
//! (import-resolver.ts:1160-1164, 3966-3985).

use super::file_node_of::file_node_of;
use super::is_python_from_import_module::is_python_from_import_module;
use super::js_import_resolver::JsImportResolver;
use crate::context::ResolutionContext;
use crate::import_path::build_python_module_index;
use crate::import_path::resolve_python_module;
use crate::types::ResolvedBy;
use crate::types::ResolvedRef;
use crate::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

/// The fork's confidence for an import resolved to its module file.
const CONFIDENCE: f64 = 0.9;

impl JsImportResolver {
    /// Links a Python `imports` reference that carries a full module path to the `file` node of that module: a dotted
    /// name (`import a.b.c`, `from .a import x`), or the module of a `from X import`, dotted or not. A bare `import x`
    /// is left to `resolve_python_submodule_import` (fork `resolveModuleImportToFile`). `None` when the module is not
    /// in the index, is the reference's own file, or has no file node. The module index is built on first use and kept
    /// for this resolver's run.
    pub fn resolve_python_module_import(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        if r.reference_kind != ReferenceKind::Edge(EdgeKind::Imports) {
            return None;
        }
        if !r.reference_name.contains('.') && !is_python_from_import_module(r, ctx) {
            return None;
        }
        let index = self
            .python_modules
            .get_or_init(|| build_python_module_index(ctx));
        let node = resolve_python_module(&r.reference_name, &r.file_path, index)
            .filter(|file| *file != r.file_path)
            .and_then(|file| file_node_of(&file, ctx))?;
        Some(ResolvedRef::new(r, &node.id, CONFIDENCE, ResolvedBy::Import))
    }
}
