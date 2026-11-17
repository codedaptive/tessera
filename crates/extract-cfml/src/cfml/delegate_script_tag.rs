//! The fork's `delegateScriptTag` (cfml-extractor.ts).

use super::CfmlExtractor;
use crate::cfscript::CfscriptExtractor;
use ::extract_base::tree_sitter::extract_tree_sitter;
use ::tree_sitter::Node;

impl CfmlExtractor<'_> {
    /// Extracts a `<cfscript>…</cfscript>` body with the cfscript grammar and merges it into the file
    /// (`merge_script_result`), lines moved down to the body's; the block's errors are the file's
    /// (`add_block_errors`). A tag without a body gives nothing.
    pub(super) fn delegate_script_tag(&mut self, script_tag: Node, parent_id: &str, parent_class: Option<&str>) {
        let mut cursor = script_tag.walk();
        let content = script_tag.named_children(&mut cursor).find(|c| c.kind() == "cf_script_content");
        let Some(content) = content else {
            return;
        };
        let start_row = u32::try_from(content.start_position().row).unwrap_or(u32::MAX);
        let mut result = extract_tree_sitter(self.file_path, &self.source[content.byte_range()], &CfscriptExtractor);
        let errors = std::mem::take(&mut result.errors);
        self.merge_script_result(result, start_row, parent_id, parent_class);
        self.add_block_errors(errors, script_tag, "cfscript", start_row);
    }
}
