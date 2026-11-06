//! Compact node projection retained by CLI graph lists.

use crate::shared::Node;
use serde_json::{json, Map, Value};

/// Projects the four CLI fields in their output order.
pub(crate) fn cli_node(node: &Node) -> Map<String, Value> {
    Map::from_iter([
        ("name".into(), json!(node.name)),
        ("kind".into(), json!(node.kind)),
        ("filePath".into(), json!(node.file_path)),
        ("startLine".into(), json!(node.start_line)),
    ])
}
