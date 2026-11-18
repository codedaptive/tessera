//! The owner path of a node's qualified name: everything before its last `::`, or empty when there is none.

use ::shared::Node;

pub(super) fn owner_of(node: &Node) -> String {
    node.qualified_name
        .rsplit_once("::")
        .map_or("", |(owner, _)| owner)
        .to_string()
}
