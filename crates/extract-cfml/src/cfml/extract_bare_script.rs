//! The fork's `extractBareScript` (cfml-extractor.ts).

use super::CfmlExtractor;
use crate::cfscript::CfscriptExtractor;
use ::extract_base::tree_sitter::extract_tree_sitter;

impl CfmlExtractor<'_> {
    /// A modern bare-script `.cfc`/`.cfm` (`component { … }`): the whole file goes to the cfscript grammar, and its
    /// result, the walker's file node included, is the file's (`fold_bare_script`).
    pub(super) fn extract_bare_script(&mut self) {
        let result = extract_tree_sitter(self.file_path, self.source, &CfscriptExtractor);
        self.fold_bare_script(result);
    }
}
