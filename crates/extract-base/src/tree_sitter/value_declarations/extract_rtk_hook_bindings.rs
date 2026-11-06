//! Only shorthand RTK hook-convention bindings become generated functions.

use super::super::{ExtractorContext, NodeExtra};
use crate::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_rtk_hook_bindings(&mut self, pattern: Node, exported: bool) {
        for binding in pattern
            .named_children(&mut pattern.walk())
            .filter(|n| n.kind() == "shorthand_property_identifier_pattern")
        {
            let name = &self.source[binding.byte_range()];
            if !regex::Regex::new(r"^use[A-Z][A-Za-z0-9]*(?:Query|Mutation)$")
                .is_ok_and(|re| re.is_match(name))
            {
                continue;
            }
            self.create_node(
                NodeKind::Function,
                name,
                binding,
                NodeExtra {
                    is_exported: Some(exported),
                    signature: Some("= RTK Query generated hook".to_string()),
                    ..Default::default()
                },
            );
        }
    }
}
