//! The fork's `delegateQueryTag` (cfml-extractor.ts).

use super::CfmlExtractor;
use crate::cfquery::CfqueryExtractor;
use ::extract_base::tree_sitter::extract_tree_sitter;
use ::tree_sitter::Node;

impl CfmlExtractor<'_> {
    /// Extracts a `<cfquery>…</cfquery>` SQL body with the cfquery grammar: its `#hash#` expressions
    /// (`#getCurrentUser().getId()#` in a WHERE clause) are real CFML calls, which the cfml grammar keeps as opaque
    /// SQL text. The grammar models no other symbol, so only its references are merged (`merge_query_refs`); the
    /// block's errors are the file's (`add_block_errors`). A tag without a body gives nothing.
    pub(super) fn delegate_query_tag(&mut self, query_tag: Node, parent_id: &str) {
        let mut cursor = query_tag.walk();
        let content = query_tag.named_children(&mut cursor).find(|c| c.kind() == "cf_query_content");
        let Some(content) = content else {
            return;
        };
        let start_row = u32::try_from(content.start_position().row).unwrap_or(u32::MAX);
        let mut result = extract_tree_sitter(self.file_path, &self.source[content.byte_range()], &CfqueryExtractor);
        let errors = std::mem::take(&mut result.errors);
        self.merge_query_refs(result, start_row, parent_id);
        self.add_block_errors(errors, query_tag, "cfquery", start_row);
    }
}
