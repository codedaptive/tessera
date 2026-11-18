//! cobol.ts:365-369 `headerName`: a section or paragraph header's name.

use super::{is_js_space_char, js_trimmed};
use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

/// The header's first word, its trailing period dropped: `PARA-NAME.` is `PARA-NAME`, `SEC-NAME SECTION.` is
/// `SEC-NAME`.
pub(crate) fn header_name<'s>(header: Node, source: WalkSource<'s>) -> &'s str {
    let text = js_trimmed(source.node_text(header));
    let text = js_trimmed(text.strip_suffix('.').unwrap_or(text));
    text.split(is_js_space_char).next().unwrap_or(text)
}
