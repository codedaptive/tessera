//! Only immediate object/intersection operands contribute synthetic alias members.

use super::super::{docstring_for, ExtractedNodeIndex, ExtractorContext, NodeExtra};
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_ts_type_alias_members(&mut self, value: Node, alias: ExtractedNodeIndex) {
        let objects: Vec<_> = match value.kind() {
            "object_type" => vec![value],
            "intersection_type" => value
                .named_children(&mut value.walk())
                .filter(|n| n.kind() == "object_type")
                .collect(),
            _ => return,
        };
        let owner = self.result.nodes[alias].id.clone();
        let name = self.result.nodes[alias].name.clone();
        let stack = self.node_stack.clone();
        self.push_scope(owner.clone());
        for object in objects {
            for member in object
                .named_children(&mut object.walk())
                .filter(|n| matches!(n.kind(), "property_signature" | "method_signature"))
            {
                let Some(key) = member.child_by_field_name("name") else {
                    continue;
                };
                let key = self.walk_source().node_text(key);
                if key.is_empty() {
                    continue;
                }
                let function_type = member.child_by_field_name("type").is_some_and(|ty| {
                    ty.named_children(&mut ty.walk())
                        .any(|n| n.kind() == "function_type")
                });
                let kind = if member.kind() == "method_signature" || function_type {
                    NodeKind::Method
                } else {
                    NodeKind::Property
                };
                self.create_node(
                    kind,
                    key,
                    member,
                    NodeExtra {
                        docstring: docstring_for(member, self),
                        signature: Some(self.walk_source().node_text(member).to_string()),
                        qualified_name: Some(format!("{name}::{key}")),
                        ..Default::default()
                    },
                );
                self.extract_type_annotations_for(member, &owner);
            }
        }
        self.node_stack = stack;
    }
}
