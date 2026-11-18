//! Property metadata does not execute accessors or initializers.

use super::super::{docstring_for, ExtractedNodeIndex, ExtractorContext, NodeExtra};
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_property(&mut self, node: Node) -> Option<ExtractedNodeIndex> {
        let hook = self.extractor.hooks().property_name(node, &self.walk_source());
        let mut cursor = node.walk();
        let name = match hook {
            Some(name) => name,
            None => {
                let syntax = node
                    .child_by_field_name("name")
                    .or_else(|| node.child_by_field_name("property"))
                    .or_else(|| {
                        node.named_children(&mut cursor)
                            .find(|n| n.kind() == "identifier")
                    })?;
                self.walk_source().node_text(syntax).to_string()
            }
        };
        if name.is_empty() {
            return None;
        }
        let ty = if matches!(
            node.kind(),
            "public_field_definition" | "field_definition" | "property_signature"
        ) {
            node.child_by_field_name("type")
        } else {
            node.named_children(&mut cursor).find(|n| {
                !matches!(
                    n.kind(),
                    "modifier"
                        | "modifiers"
                        | "identifier"
                        | "accessor_list"
                        | "accessors"
                        | "equals_value_clause"
                )
            })
        };
        let ty = ty.map(|n| {
            self.walk_source().node_text(n)
                .strip_prefix(':')
                .unwrap_or(self.walk_source().node_text(n))
                .trim_start()
        });
        let index = self.create_node(
            NodeKind::Property,
            &name,
            node,
            NodeExtra {
                docstring: docstring_for(node, self),
                signature: Some(
                    ty.filter(|s| !s.is_empty())
                        .map_or_else(|| name.clone(), |ty| format!("{ty} {name}")),
                ),
                visibility: self.extractor.metadata().visibility_in(node, &self.walk_source()),
                is_static: Some(self.extractor.metadata().is_static_in(node, &self.walk_source()).unwrap_or(false)),
                ..Default::default()
            },
        )?;
        self.extract_decorators(node, index);
        self.extract_type_annotations_for(node, &self.result.nodes[index].id.clone());
        Some(index)
    }
}
