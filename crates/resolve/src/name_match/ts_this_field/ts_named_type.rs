//! `ts_named_type`: the class or interface a written type stands for in a TS/JS file.

use super::ts_imported_node::ts_imported_node;
use super::ts_named::TsNamed;
use super::ts_type_declared_in::ts_type_declared_in;
use crate::name_match::method_call::ts_outside_type_declaration;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{Node, NodeKind};

/// What `written` (`Disposable`, `lsp.Emitter`) names in `from`'s file, read in `from`'s language (fork
/// `tsNamedType`, `name-matcher.ts:30551-30589`, its `at` moved to that file and language), in three branches:
/// - the file imports `written`'s first segment from a package outside the project (`ts_outside_type_declaration`,
///   :30563-30566): `Outside` when no project file declares that package's module, else the class or interface named
///   by `written`'s last segment in the file that does (`ts_type_declared_in`), else `Missing`;
/// - the file imports it otherwise (`ts_imported_node`, :30567-30580): the node the import resolves to if it is a
///   class or interface, else the first class or interface its file declares under the node's name (a constant of
///   the same name, as vscode's `ILogService` decorator, stands beside the interface); `Missing` when the import
///   resolves to nothing;
/// - no import (:30581-30582): a plain name is the first class or interface of that name in `from`'s file other than
///   the node whose id is `skip` (the fork's `from.id`; `ts_known_type_call` passes none, as the fork's `id: ''`); a
///   dotted name is `Missing`.
///
/// The fork's `isMergedAmbientDeclaration` refusal of a type several `declare module` blocks merge is not ported (see
/// `ts_imported_node`), nor its memo per context.
pub(super) fn ts_named_type(
    written: &str,
    from: &Node,
    skip: Option<&str>,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> TsNamed {
    let found = |node: Option<Node>| node.map_or(TsNamed::Missing, TsNamed::Found);
    let mut at = r.clone();
    at.file_path = from.file_path.clone();
    at.language = from.language;
    let last = written.rsplit('.').next().unwrap_or(written);
    if let Some(ambient) = ts_outside_type_declaration(written, last, &at, ctx, imports) {
        return ambient.map_or(TsNamed::Outside, |file| found(ts_type_declared_in(&file, last, ctx)));
    }
    match ts_imported_node(written, from, r, ctx, imports) {
        Some(None) => TsNamed::Missing,
        Some(Some(node)) if matches!(node.kind, NodeKind::Class | NodeKind::Interface) => TsNamed::Found(node),
        Some(Some(node)) => found(ts_type_declared_in(&node.file_path, &node.name, ctx)),
        None if written.contains('.') => TsNamed::Missing,
        None => found(ctx.get_nodes_in_file(&from.file_path).into_iter().find(|n| {
            Some(n.id.as_str()) != skip
                && n.name == written
                && matches!(n.kind, NodeKind::Class | NodeKind::Interface)
        })),
    }
}
