//! The fork's `tagAttr` (cfml-extractor.ts).

use super::CfmlExtractor;
use ::tree_sitter::Node;

impl CfmlExtractor<'_> {
    /// The text of attribute `name` on `tag`: `None` when the tag has no such attribute, an empty string when its
    /// value is not plain text (see `tag_attr_value_node`).
    pub(super) fn tag_attr(&self, tag: Node, name: &str) -> Option<String> {
        let value = self.tag_attr_value_node(tag, name, false)?;
        Some(value.map_or_else(String::new, |v| self.source[v.byte_range()].to_string()))
    }
}
