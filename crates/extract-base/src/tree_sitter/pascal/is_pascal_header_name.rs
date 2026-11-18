//! Whether a node is the name a Pascal routine header declares (the fork's isPascalHeaderName,
//! tree-sitter.ts:9911-9920).

use super::super::ExtractorContext;
use super::PASCAL_JS_SPACE;
use ::tree_sitter::Node;
use regex::Regex;
use std::sync::LazyLock;

/// `/^\s*(?:class\s+)?(?:procedure|function|constructor|destructor|operator)\s+$/i`, JavaScript's `\s`, ASCII folding.
static HEADER_PREFIX: LazyLock<Regex> = LazyLock::new(|| {
    let s = PASCAL_JS_SPACE;
    Regex::new(&format!(
        r"^{s}*(?:(?i-u:class){s}+)?(?i-u:procedure|function|constructor|destructor|operator){s}+$"
    ))
    .unwrap_or_else(|err| panic!("invalid Pascal header prefix regex: {err}"))
});

impl ExtractorContext<'_> {
    /// `TFoo.Bar` in `procedure TFoo.Bar;`, which a tree with errors may parse as a statement: on a tree with errors,
    /// whether the node's line up to its column (in UTF-16 units) is a routine header's keywords. Never on a clean
    /// tree.
    pub(crate) fn is_pascal_header_name(&mut self, node: Node) -> bool {
        if !self.pascal_tree_broken(node) {
            return false;
        }
        let row = self.layer.start_position(node).row;
        let column = usize::try_from(self.position(row, self.layer.start_byte(node)).1).unwrap_or(usize::MAX);
        let line = self.pascal_source_lines().get(row).map_or("", String::as_str);
        let units: Vec<u16> = line.encode_utf16().take(column).collect();
        HEADER_PREFIX.is_match(&String::from_utf16_lossy(&units))
    }
}
