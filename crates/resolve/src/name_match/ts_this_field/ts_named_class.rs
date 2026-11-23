//! `ts_named_class`: the class a name stands for in a TS/JS class's file.

use super::ts_imported_node::ts_imported_node;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{Node, NodeKind};

/// The class `name` names in `from`'s file (fork `tsNamedClass`, `name-matcher.ts:30919-30938`): when the file
/// imports `name`, the class or component its import resolves to, through aliases and re-exports
/// (`ts_imported_node`), else nothing; without such an import, the first class of that name the file declares. The
/// fork's memo per context is not ported.
pub(super) fn ts_named_class(
    name: &str,
    from: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> Option<Node> {
    match ts_imported_node(name, from, r, ctx, imports) {
        Some(imported) => imported.filter(|n| matches!(n.kind, NodeKind::Class | NodeKind::Component)),
        None => ctx
            .shared_nodes_in_file(&from.file_path)
            .iter()
            .find(|n| n.kind == NodeKind::Class && n.name == name)
            .cloned(),
    }
}
