//! The fork's `pushInheritanceRefs` (cfml-extractor.ts).

use super::CfmlExtractor;
use ::shared::EdgeKind;
use ::tree_sitter::Node;

impl CfmlExtractor<'_> {
    /// One `kind` reference from `from` per name in the comma-separated attribute value `list`, trimmed, empty
    /// names skipped, each at the start of `tag`.
    pub(super) fn push_inheritance_refs(&mut self, from: &str, list: Option<String>, kind: EdgeKind, tag: Node) {
        let Some(list) = list else {
            return;
        };
        for name in list.split(',').map(str::trim).filter(|n| !n.is_empty()) {
            let reference = self.file_ref(from, name.to_string(), kind, tag);
            self.result.unresolved_references.push(reference);
        }
    }
}
