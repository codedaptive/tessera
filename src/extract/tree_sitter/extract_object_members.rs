//! Owned functions run under the literal's owner; other members use the caller-selected value scope.

use super::{owned_member, ExtractorContext};
use crate::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_object_members(
        &mut self,
        object: Node,
        owner: &str,
        values_under_owner: bool,
        global: bool,
    ) {
        let enclosing = self.node_stack.clone();
        let mut owner_stack = if global {
            enclosing.iter().take(1).cloned().collect()
        } else {
            enclosing.clone()
        };
        owner_stack.push(owner.to_string());
        let value_stack = if values_under_owner {
            owner_stack.clone()
        } else {
            enclosing.clone()
        };
        self.node_stack = value_stack.clone();
        self.capture_fn_refs(object);
        for member in object.named_children(&mut object.walk()) {
            if let Some((function, key)) = owned_member(member) {
                self.node_stack = owner_stack.clone();
                self.extract_callable(function, NodeKind::Function, Some(key));
            } else {
                self.node_stack = value_stack.clone();
                self.visit_function_body(member, "");
            }
        }
        self.node_stack = enclosing;
    }
}
