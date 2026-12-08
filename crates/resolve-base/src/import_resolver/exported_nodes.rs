//! `exported_nodes`: the nodes a file exports.

use super::is_js_family_file::is_js_family_file;
use crate::context::ResolutionContext;
use ::shared::Node;
use ::shared::NodeKind;

/// The file's nodes the extractor flagged `is_exported`, in index order. Python has no export keyword: every
/// module-level def is importable and the extractor flags none, so a file ending `.py` also gives its module-level
/// functions, classes, variables and constants, those whose qualified name holds no `::` (import-resolver.ts:296-300,
/// 607-608, 660 at 4fdda779). In a JS-family file only the file's own bindings (qualified name equal to the name) are
/// given: a flagged member of an object (`d::f`) is no export by its name; a local export clause naming it
/// (`exported_by_name`) or `exported_member` answers for it (import-resolver.ts:301-310 at 4fdda779).
pub fn exported_nodes(file: &str, ctx: &dyn ResolutionContext) -> Vec<Node> {
    let python = file.ends_with(".py");
    let js_family = is_js_family_file(file);
    let mut nodes = ctx.get_nodes_in_file(file);
    nodes.retain(|n| {
        (n.is_exported == Some(true) && !(js_family && n.qualified_name != n.name))
            || (python && is_python_module_level_def(n))
    });
    nodes
}

/// A def at module level: what `from mod import name` can bind.
fn is_python_module_level_def(n: &Node) -> bool {
    matches!(
        n.kind,
        NodeKind::Function | NodeKind::Class | NodeKind::Variable | NodeKind::Constant
    ) && !n.qualified_name.contains("::")
}
