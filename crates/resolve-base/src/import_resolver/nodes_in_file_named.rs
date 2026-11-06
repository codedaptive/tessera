//! `nodes_in_file_named`: a file's nodes with one name, in index order.

use crate::resolve::context::ResolutionContext;
use crate::shared::Node;

/// The file's nodes named `name`, in `get_nodes_in_file` order.
pub fn nodes_in_file_named(file: &str, name: &str, ctx: &dyn ResolutionContext) -> Vec<Node> {
    let mut nodes = ctx.get_nodes_in_file(file);
    nodes.retain(|n| n.name == name);
    nodes
}
