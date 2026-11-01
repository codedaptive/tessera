//! `node_list_line`: one node in a callers or callees list.

use crate::shared::Node;

use super::line_suffix::line_suffix;

/// The fork's list line: `- <name> (<kind>) - <path>:<line>`, then ` — via <label>` when the relationship is not a
/// plain call (`edge_label`).
pub fn node_list_line(node: &Node, label: Option<&str>) -> String {
    let via = label.map(|l| format!(" — via {l}")).unwrap_or_default();
    format!(
        "- {} ({}) - {}{}{via}",
        node.name,
        node.kind,
        node.file_path,
        line_suffix(node.start_line)
    )
}
