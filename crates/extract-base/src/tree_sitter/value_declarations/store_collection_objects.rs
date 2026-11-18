//! Only pair-valued actions, mutations and getters objects are store collections.

use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

pub(crate) fn store_collection_objects<'t>(config: Node<'t>, source: &WalkSource<'_>) -> Vec<Node<'t>> {
    config
        .named_children(&mut config.walk())
        .filter(|n| n.kind() == "pair")
        .filter_map(|member| {
            let key = member.child_by_field_name("key")?;
            if !matches!(
                source.node_text(key),
                "actions" | "mutations" | "getters"
            ) {
                return None;
            }
            member
                .child_by_field_name("value")
                .filter(|n| matches!(n.kind(), "object" | "object_expression"))
        })
        .collect()
}
