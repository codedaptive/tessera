//! Global-host assignments get file containment; other dotted objects keep their enclosing container.

use super::{
    super::{docstring_for, initializer_signature, ExtractorContext, NodeExtra},
    object_owner_path::object_owner_path,
};
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_assigned_object_owner(&mut self, node: Node, module_level: bool) -> bool {
        let Some(object) = node
            .child_by_field_name("right")
            .and_then(|n| self.owned_object_value(n))
        else {
            return false;
        };
        let Some(path) = node
            .child_by_field_name("left")
            .and_then(|n| object_owner_path(n, &self.walk_source()))
        else {
            return false;
        };
        if path.len() == 1 && !module_level {
            return false;
        }
        let Some(name) = path.last() else {
            return false;
        };
        let qualified = (path.len() > 1).then(|| path.join("."));
        let global = path.len() > 1
            && path
                .first()
                .is_some_and(|n| matches!(n.as_str(), "window" | "globalThis"));
        let stack = self.node_stack.clone();
        if global {
            self.node_stack.truncate(1);
        }
        let statement = node
            .parent()
            .filter(|n| n.kind() == "expression_statement")
            .unwrap_or(node);
        let created = self.create_node_with_target(
            NodeKind::Variable,
            name,
            node,
            NodeExtra {
                docstring: docstring_for(statement, self),
                signature: Some(initializer_signature(self.walk_source().node_text(object))),
                is_exported: Some(false),
                qualified_name: qualified.clone(),
                ..Default::default()
            },
            path.len() == 1 || global,
        );
        self.node_stack = stack;
        let Some(index) = created else {
            return false;
        };
        let owner = self.result.nodes[index].id.clone();
        if let Some(qualified) = qualified {
            self.object_path_owners.insert(owner.clone(), qualified);
        }
        self.extract_object_members(object, &owner, false, global);
        true
    }
}
