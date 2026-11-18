//! A Pascal `declType`: a class, interface, enum or type alias (tree-sitter.ts:9097-9170).

use super::super::{ExtractorContext, NodeExtra};
use super::pascal_named_child;
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// The name lives on the `declType`, the inner node decides the kind: a `declClass` is a class (with its
    /// ancestors and members), a `declIntf` an interface (with its members), a `type` holding a `declEnum` an enum
    /// (with its values), and anything else (a plain `type`, a forward declaration) a type alias.
    pub(crate) fn extract_pascal_decl_type(&mut self, node: Node) {
        let Some(name) = node.child_by_field_name("name") else {
            return;
        };
        let name = self.walk_source().node_text(name);
        let class = pascal_named_child(node, "declClass");
        let interface = pascal_named_child(node, "declIntf");
        let type_child = pascal_named_child(node, "type");
        if let Some(class) = class {
            let Some(index) = self.create_node(NodeKind::Class, name, node, NodeExtra::default()) else {
                return;
            };
            let id = self.result.nodes[index].id.clone();
            self.extract_pascal_inheritance(class, &id);
            self.visit_pascal_members(id, class);
        } else if let Some(interface) = interface {
            if let Some(index) = self.create_node(NodeKind::Interface, name, node, NodeExtra::default()) {
                self.visit_pascal_members(self.result.nodes[index].id.clone(), interface);
            }
        } else if let Some(declared) = type_child.and_then(|t| pascal_named_child(t, "declEnum")) {
            if let Some(index) = self.create_node(NodeKind::Enum, name, node, NodeExtra::default()) {
                self.extract_pascal_enum_values(self.result.nodes[index].id.clone(), declared);
            }
        } else {
            // A plain `type TFoo = string`, or no inner type: a forward declaration or a simple alias.
            self.create_node(NodeKind::TypeAlias, name, node, NodeExtra::default());
        }
    }

    /// Each named child of a class or interface body, visited with the type's node as its parent.
    fn visit_pascal_members(&mut self, owner: String, body: Node) {
        self.push_scope(owner);
        self.visit_named_children(body);
        self.pop_scope();
    }

    /// One enum member per named `declEnumValue`, contained by the enum.
    fn extract_pascal_enum_values(&mut self, owner: String, declared: Node) {
        self.push_scope(owner);
        let mut cursor = declared.walk();
        for value in declared.named_children(&mut cursor) {
            if value.kind() != "declEnumValue" {
                continue;
            }
            if let Some(name) = value.child_by_field_name("name") {
                let name = self.walk_source().node_text(name);
                self.create_node(NodeKind::EnumMember, name, value, NodeExtra::default());
            }
        }
        self.pop_scope();
    }
}
