//! A Swift property inside a type (f2b04c92 tree-sitter.ts:1857-1928).

use super::swift_property_info;
use crate::tree_sitter::DispatchOutcome;
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::NodeExtra;
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// A stored instance property is a field; a `static let`/`static var` a constant/variable of the type; a
    /// computed property a property whose getter is walked under it. The wrapper attributes and declared type
    /// are the enclosing type's dependencies. Only a created computed property stops the child walk.
    pub(crate) fn extract_swift_member_property(&mut self, node: Node) -> DispatchOutcome {
        let owner = self.node_stack.last().cloned();
        let (name, is_let, is_computed) = swift_property_info(node, self.source);
        let metadata = self.extractor.metadata();
        let mut computed = None;
        if let Some(name) = name {
            let is_static = metadata.is_static(node).unwrap_or(false);
            let kind = match (is_computed, is_static, is_let) {
                (true, ..) => NodeKind::Property,
                (false, true, true) => NodeKind::Constant,
                (false, true, false) => NodeKind::Variable,
                (false, false, _) => NodeKind::Field,
            };
            let text = self.source[name.byte_range()].to_string();
            let extra = NodeExtra {
                visibility: metadata.visibility(node),
                is_static: Some(is_static),
                ..NodeExtra::default()
            };
            computed = self
                .create_node(kind, &text, node, extra)
                .filter(|_| is_computed);
        }
        if let Some(owner) = owner {
            if let Some(index) = self.result.nodes.iter().position(|n| n.id == owner) {
                self.extract_decorators(node, index);
            }
            self.extract_variable_type_annotation(node);
            // Wrapper arguments name types by metatype (`@Siblings(through: Pivot.self)`): those are dependencies too.
            let mut cursor = node.walk();
            let modifiers = node.named_children(&mut cursor).find(|c| c.kind() == "modifiers");
            if let Some(modifiers) = modifiers {
                self.walk_attribute_arguments(modifiers, None);
            }
        }
        let Some(property) = computed else {
            return DispatchOutcome::ContinueChildren;
        };
        let mut cursor = node.walk();
        let getter = node
            .named_children(&mut cursor)
            .find(|c| matches!(c.kind(), "computed_property" | "protocol_property_requirements"));
        if let Some(getter) = getter {
            self.push_scope(self.result.nodes[property].id.clone());
            self.visit_function_body(getter, "");
            self.pop_scope();
        }
        DispatchOutcome::Stop
    }

    fn walk_attribute_arguments(&mut self, node: Node, parent: Option<Node>) {
        self.extract_static_member_ref(node, parent);
        let mut cursor = node.walk();
        let children: Vec<Node> = node.named_children(&mut cursor).collect();
        for child in children {
            self.walk_attribute_arguments(child, Some(node));
        }
    }
}
