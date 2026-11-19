//! `exported_nodes`: the nodes a file exports.

use crate::context::ResolutionContext;
use ::shared::Node;
use ::shared::NodeKind;

/// The file's nodes the extractor flagged `is_exported`, in index order. Python has no export keyword: every
/// module-level def is importable and the extractor flags none, so a file ending `.py` also gives its module-level
/// functions, classes, variables and constants, those whose qualified name holds no `::` (import-resolver.ts:296-300,
/// 607-608, 660 at 4fdda779).
pub fn exported_nodes(file: &str, ctx: &dyn ResolutionContext) -> Vec<Node> {
    let python = file.ends_with(".py");
    let mut nodes = ctx.get_nodes_in_file(file);
    nodes.retain(|n| n.is_exported == Some(true) || (python && is_python_module_level_def(n)));
    nodes
}

/// A def at module level: what `from mod import name` can bind.
fn is_python_module_level_def(n: &Node) -> bool {
    matches!(
        n.kind,
        NodeKind::Function | NodeKind::Class | NodeKind::Variable | NodeKind::Constant
    ) && !n.qualified_name.contains("::")
}
