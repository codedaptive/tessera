//! `file_node_of`: the file node of a file.

use crate::context::ResolutionContext;
use ::shared::Node;
use ::shared::NodeKind;

/// The `file` node among the file's nodes.
pub fn file_node_of(file: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    ctx.get_nodes_in_file(file)
        .into_iter()
        .find(|n| n.kind == NodeKind::File)
}
