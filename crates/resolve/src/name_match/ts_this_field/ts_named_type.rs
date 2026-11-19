//! `ts_named_type`: the class or interface a written supertype stands for in a TS/JS class's file.

use super::ts_imported_node::ts_imported_node;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{Node, NodeKind};

/// A class or interface.
fn is_member_owner(n: &Node) -> bool {
    matches!(n.kind, NodeKind::Class | NodeKind::Interface)
}

/// The class or interface `written` (`Disposable`, `lsp.Emitter`) names in `from`'s file (fork `tsNamedType`,
/// `name-matcher.ts:30551-30589`). When the file imports `written`'s first segment: the node the import resolves to
/// (`ts_imported_node`) if it is a class or interface, else the first class or interface its file declares under the
/// node's name (a constant of the same name, as vscode's `ILogService` decorator, stands beside the interface); None
/// when the import resolves to nothing. The fork's branch for an import from outside the project (:30570-30572,
/// `tsOutsideTypeDeclaration`) is not reached here: the crate's port of it
/// (`method_call/ts_outside_type_declaration.rs`) is private to `method_call`, so an import that resolves to nothing
/// is None. Without an import, a plain name is the first class or interface of that name in `from`'s file other than
/// `from`; a dotted one is None. The fork's memo per context is not ported.
pub(super) fn ts_named_type(
    written: &str,
    from: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> Option<Node> {
    match ts_imported_node(written, from, r, ctx, imports) {
        Some(imported) => {
            let node = imported?;
            if is_member_owner(&node) {
                return Some(node);
            }
            ctx.get_nodes_in_file(&node.file_path)
                .into_iter()
                .find(|n| n.name == node.name && is_member_owner(n))
        }
        None if !written.contains('.') => ctx
            .get_nodes_in_file(&from.file_path)
            .into_iter()
            .find(|n| n.id != from.id && n.name == written && is_member_owner(n)),
        None => None,
    }
}
