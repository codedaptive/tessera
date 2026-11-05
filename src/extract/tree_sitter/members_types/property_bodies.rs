//! C# accessor bodies execute in source order, before the property's value.

use super::super::ExtractorContext;
use crate::shared::Language;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn property_bodies<'tree>(&self, node: Node<'tree>) -> Vec<Node<'tree>> {
        if self.extractor.language() != Language::Csharp {
            return Vec::new();
        }
        let mut bodies = Vec::new();
        if let Some(accessors) = node.child_by_field_name("accessors") {
            let mut cursor = accessors.walk();
            for accessor in accessors
                .named_children(&mut cursor)
                .filter(|n| n.kind() == "accessor_declaration")
            {
                bodies.extend(accessor.child_by_field_name("body"));
            }
        }
        bodies.extend(node.child_by_field_name("value"));
        bodies
    }
}
