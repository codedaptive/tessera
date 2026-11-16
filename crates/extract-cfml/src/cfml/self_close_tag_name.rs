//! The fork's `selfCloseTagName` (cfml-extractor.ts).

use super::CfmlExtractor;
use ::tree_sitter::Node;

/// How far into the tag the fork looks for its name (`source.slice(start, start + 64)`).
const NAME_WINDOW: usize = 64;

impl CfmlExtractor<'_> {
    /// A void tag's name, lowercased, without the `cf` prefix (`<cfInclude …>` is `include`): the grammar keeps no
    /// node for it, so it is the text after `<cf` (any case) matching `[A-Za-z_]\w*`, within the tag's first 64
    /// characters.
    pub(super) fn self_close_tag_name(&self, tag: Node) -> Option<String> {
        let window: String = self.source[tag.start_byte()..].chars().take(NAME_WINDOW).collect();
        let rest = window.get(3..).filter(|_| window.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("<cf")))?;
        let name: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
        name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_').then(|| name.to_lowercase())
    }
}
