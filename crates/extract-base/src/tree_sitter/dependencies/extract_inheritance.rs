//! Extends and implements references from a declaration's supertype clauses (f2b04c92 tree-sitter.ts
//! extractInheritance 7750-8170).

use super::super::execution::{inheritance_links, is_dart_type_name, vbnet_supertype_links};
use super::super::ExtractorContext;
use crate::markup::bare_ref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Every supertype `node` writes, as references from `owner_id` in source order, positioned on each supertype.
    /// The owner is the caller's choice; this pushes no scope. A Dart extension's `on` type is a dependency, not a
    /// supertype (#2327). Containers (Go's `field_declaration_list`, TS's `class_heritage`) are read through.
    pub(crate) fn extract_inheritance_for(&mut self, node: Node, owner_id: &str) {
        stack_guard!();
        let language = self.extractor.language();
        if language == Language::Dart && node.kind() == "extension_declaration" {
            let mut cursor = node.walk();
            let on_types: Vec<Node> = node.children_by_field_name("class", &mut cursor).collect();
            for on_type in on_types {
                self.link_dart_types(on_type, owner_id);
            }
        }
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            for (name, kind, at) in inheritance_links(node.kind(), child, self.source, language) {
                self.link_from(owner_id, name, kind, at);
            }
            if language == Language::Vbnet {
                for (name, kind, at) in vbnet_supertype_links(child, self.source) {
                    self.link_from(owner_id, name, kind, at);
                }
            }
            if matches!(child.kind(), "field_declaration_list" | "class_heritage") {
                self.extract_inheritance_for(child, owner_id);
            }
        }
    }

    /// The same references from the active scope's owner.
    pub fn extract_inheritance(&mut self, node: Node) {
        let Some(owner) = self.node_stack.last().cloned() else {
            return;
        };
        self.extract_inheritance_for(node, &owner);
    }

    /// Every type a Dart type subtree names (languages/dart.ts pushDartTypeRefs 22-44).
    pub(crate) fn link_dart_types(&mut self, node: Node, owner_id: &str) {
        if node.kind() == "type_identifier" {
            if is_dart_type_name(node, self.source) {
                self.link_from(
                    owner_id,
                    self.source[node.byte_range()].to_string(),
                    EdgeKind::References,
                    node,
                );
            }
            return;
        }
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            self.link_dart_types(child, owner_id);
        }
    }

    fn link_from(&mut self, owner_id: &str, name: String, kind: EdgeKind, at: Node) {
        let (line, column) = self.position(at.start_position().row, at.start_byte());
        self.result
            .unresolved_references
            .push(bare_ref(owner_id, name, kind, line, column));
    }
}
