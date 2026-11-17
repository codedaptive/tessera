//! The generic `cf_tag` case of the fork's `visitTag` (cfml-extractor.ts).

use super::CfmlExtractor;
use ::tree_sitter::Node;

impl CfmlExtractor<'_> {
    /// A `<cfinterface>` at declaration scope outside any component is extracted whole and returns true. A
    /// `<cfloop condition="hasNext()">` records its condition, the one common tag attribute whose plain-text value
    /// is a CFML expression rather than a literal, and returns false, as every other tag does, so its children are
    /// walked.
    pub(super) fn visit_cf_tag(&mut self, tag: Node, container_id: &str, parent_class: Option<&str>, decl_scope: bool) -> bool {
        let name = self.cf_tag_name(tag);
        if name.as_deref() == Some("interface") && decl_scope && parent_class.is_none() {
            self.extract_interface_tag(tag, container_id);
            return true;
        }
        if name.as_deref() == Some("loop") {
            let start = self.cf_start_tag(tag).unwrap_or(tag);
            if let Some(Some(condition)) = self.tag_attr_value_node(start, "condition", false) {
                self.add_tag_expression(condition, container_id);
            }
        }
        false
    }
}
