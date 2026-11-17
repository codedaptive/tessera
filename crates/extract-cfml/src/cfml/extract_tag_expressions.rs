//! The fork's `extractTagExpressions` (cfml-extractor.ts).

use super::CfmlExtractor;
use crate::cfscript::CfscriptExtractor;
use ::extract_base::tree_sitter::extract_tree_sitter;

impl CfmlExtractor<'_> {
    /// Extracts the calls of the expressions `visit_tag` recorded through the same cfscript extraction a
    /// `<cfscript>` body gets: one parse per file, not one per expression (see `tag_expression_source` and
    /// `adopt_tag_expression_refs`).
    pub(super) fn extract_tag_expressions(&mut self) {
        if self.tag_expressions.is_empty() {
            return;
        }
        let text = self.tag_expression_source();
        let result = extract_tree_sitter(self.file_path, &text, &CfscriptExtractor);
        self.adopt_tag_expression_refs(result);
    }
}
