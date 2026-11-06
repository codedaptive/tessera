//! Definition attribution for a nonempty overload group.

use super::cli_node;
use crate::shared::Node;
use serde_json::{json, Map, Value};

/// The first overload supplies the heading; every overload contributes a root.
pub(crate) fn cli_definition(group: &[Node]) -> Map<String, Value> {
    let head = &group[0];
    let mut definition = cli_node(head);
    definition.insert("id".into(), json!(head.id));
    definition.insert("qualifiedName".into(), json!(head.qualified_name));
    definition.insert("language".into(), json!(head.language));
    Map::from_iter([
        ("definition".into(), Value::Object(definition)),
        (
            "roots".into(),
            json!(group.iter().map(|node| &node.id).collect::<Vec<_>>()),
        ),
    ])
}
