//! `format_node_list`: a titled list of nodes.

use std::collections::HashMap;

use crate::shared::Node;

use super::node_list_line::node_list_line;

/// The fork's `formatNodeList`: `**<title> (<n> found)**`, a blank line, then one `node_list_line` per node, each
/// with its label from `labels` (by node id) when it has one.
pub fn format_node_list(nodes: &[Node], title: &str, labels: &HashMap<String, String>) -> String {
    let mut lines = vec![
        format!("**{title} ({} found)**", nodes.len()),
        String::new(),
    ];
    for node in nodes {
        lines.push(node_list_line(
            node,
            labels.get(&node.id).map(String::as_str),
        ));
    }
    lines.join("\n")
}
