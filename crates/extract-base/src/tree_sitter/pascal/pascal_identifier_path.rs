//! The identifiers of a plain dotted Pascal name (the fork's pascalIdentifierPath, tree-sitter.ts:10126-10139).

use super::super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// `FProvider.Value` is `[FProvider, Value]`, `Self.A.B` is `[Self, A, B]`: each `exprDot`'s last named child, from
    /// the outermost in, down to an identifier head. `None` when a link or the head is anything else.
    pub(crate) fn pascal_identifier_path(&self, dot: Node) -> Option<Vec<String>> {
        let mut links = Vec::new();
        let mut n = dot;
        while n.kind() == "exprDot" {
            let last = n.named_child(n.named_child_count().checked_sub(1)?).filter(|l| l.kind() == "identifier")?;
            links.push(self.walk_source().node_text(last).to_string());
            n = n.named_child(0)?;
        }
        if n.kind() != "identifier" {
            return None;
        }
        links.push(self.walk_source().node_text(n).to_string());
        links.reverse();
        Some(links)
    }
}
