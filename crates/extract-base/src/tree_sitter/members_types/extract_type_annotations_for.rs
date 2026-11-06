//! Native type-position dispatch precedes the common configured parameter and return passes.

use super::super::{dependencies::type_annotations_enabled, ExtractorContext};
use crate::shared::Language;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_type_annotations_for(&mut self, node: Node, owner_id: &str) {
        let language = self.extractor.language();
        if !type_annotations_enabled(language) {
            return;
        }
        match language {
            Language::Csharp => {
                self.extract_csharp_type_refs(node, owner_id);
                return;
            }
            Language::Php => {
                self.extract_php_type_refs(node, owner_id);
                return;
            }
            Language::Dart => {
                self.extract_dart_type_refs(node, owner_id);
                return;
            }
            _ => {}
        }
        let mut cursor = node.walk();
        if language == Language::Scala {
            for params in node
                .named_children(&mut cursor)
                .filter(|n| n.kind() == "parameters")
            {
                self.extract_type_refs_from_subtree_for(params, owner_id);
            }
        } else {
            let field = self.extractor.params_field();
            if let Some(params) = node.child_by_field_name(if field.is_empty() {
                "parameters"
            } else {
                field
            }) {
                self.extract_type_refs_from_subtree_for(params, owner_id);
            }
        }
        let field = self.extractor.return_field();
        if let Some(returns) = node.child_by_field_name(if field.is_empty() {
            "return_type"
        } else {
            field
        }) {
            self.extract_type_refs_from_subtree_for(returns, owner_id);
        }
        if language == Language::Scala {
            if let Some(bounds) = node
                .named_children(&mut cursor)
                .find(|n| n.kind() == "type_parameters")
            {
                self.extract_type_refs_from_subtree_for(bounds, owner_id);
            }
        }
        // A return field can also be this child: the source intentionally emits both passes.
        if let Some(annotation) = node
            .named_children(&mut cursor)
            .find(|n| n.kind() == "type_annotation")
        {
            self.extract_type_refs_from_subtree_for(annotation, owner_id);
        };
    }
}
