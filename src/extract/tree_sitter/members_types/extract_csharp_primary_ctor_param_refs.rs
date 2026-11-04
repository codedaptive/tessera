//! Primary constructor parameters live in a direct parameter_list, not a parameters field.

use super::super::ExtractorContext;
use crate::shared::Language;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_csharp_primary_ctor_param_refs(&mut self, node: Node, owner: &str) {
        if self.extractor.language() != Language::Csharp {
            return;
        }
        let mut cursor = node.walk();
        let Some(params) = node
            .named_children(&mut cursor)
            .find(|n| n.kind() == "parameter_list")
        else {
            return;
        };
        for param in params
            .named_children(&mut cursor)
            .filter(|n| n.kind() == "parameter")
        {
            if let Some(ty) = param.child_by_field_name("type") {
                self.walk_csharp_type_position(ty, owner);
            }
        }
    }
}
