//! The fork's `cfStartTag` (cfml-extractor.ts).

use super::CfmlExtractor;
use ::tree_sitter::Node;

impl CfmlExtractor<'_> {
    /// A generic `cf_tag`'s start tag (`cf_start_tag` or `cf_start_tag_with_selfclose`), where its name and
    /// attributes live.
    pub(super) fn cf_start_tag<'t>(&self, tag: Node<'t>) -> Option<Node<'t>> {
        let mut cursor = tag.walk();
        let found = tag
            .named_children(&mut cursor)
            .find(|c| matches!(c.kind(), "cf_start_tag" | "cf_start_tag_with_selfclose"));
        found
    }
}
