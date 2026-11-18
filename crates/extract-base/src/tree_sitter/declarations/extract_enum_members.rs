//! Enum member names from one member node, returning the first created (f2b04c92 tree-sitter.ts:3043-3076).

use crate::tree_sitter::ExtractedNodeIndex;
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::NodeExtra;
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// One `name` field mints one member spanning the node; a Swift multi-case entry (`case put, delete`) has
    /// one `name` per case and each case spans its own name. Without a name field, every identifier child is a
    /// member, and a childless node is its own name. Members are contained by the active enum owner.
    pub(crate) fn extract_enum_members(&mut self, node: Node) -> Option<ExtractedNodeIndex> {
        let mut cursor = node.walk();
        let names: Vec<Node> = node.children_by_field_name("name", &mut cursor).collect();
        if let [name] = names[..] {
            return self.create_enum_member(name, node);
        }
        if !names.is_empty() {
            return names
                .into_iter()
                .map(|name| self.create_enum_member(name, name))
                .reduce(|first, created| first.or(created))
                .flatten();
        }
        let mut cursor = node.walk();
        let identifiers: Vec<Node> = node
            .named_children(&mut cursor)
            .filter(|c| matches!(c.kind(), "simple_identifier" | "identifier" | "property_identifier"))
            .collect();
        if identifiers.is_empty() {
            return if node.named_child_count() == 0 {
                self.create_enum_member(node, node)
            } else {
                None
            };
        }
        identifiers
            .into_iter()
            .map(|identifier| self.create_enum_member(identifier, identifier))
            .reduce(|first, created| first.or(created))
            .flatten()
    }

    fn create_enum_member(&mut self, name: Node, span: Node) -> Option<ExtractedNodeIndex> {
        let text = self.walk_source().node_text(name).to_string();
        self.create_node(NodeKind::EnumMember, &text, span, NodeExtra::default())
    }
}
