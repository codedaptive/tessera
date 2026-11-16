//! The fork's `cfTagName` (cfml-extractor.ts).

use super::CfmlExtractor;
use ::tree_sitter::Node;

impl CfmlExtractor<'_> {
    /// A generic `cf_tag`'s name from its start tag, lowercased, without the `cf` prefix (`<cfLoop>` is `loop`).
    pub(super) fn cf_tag_name(&self, tag: Node) -> Option<String> {
        let start = self.cf_start_tag(tag)?;
        let mut cursor = start.walk();
        let name = start.named_children(&mut cursor).find(|c| c.kind() == "cf_tag_name")?;
        Some(self.source[name.byte_range()].to_lowercase())
    }
}
