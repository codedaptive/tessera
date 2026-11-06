//! `exported_nodes`: the nodes a file flags as exported.

use crate::resolve::context::ResolutionContext;
use crate::shared::Node;

/// The file's nodes the extractor flagged `is_exported`, in index order.
pub fn exported_nodes(file: &str, ctx: &dyn ResolutionContext) -> Vec<Node> {
    let mut nodes = ctx.get_nodes_in_file(file);
    nodes.retain(|n| n.is_exported == Some(true));
    nodes
}
