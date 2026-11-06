//! The text an import statement is read from (f2b04c92 tree-sitter.ts:948-957).

use super::super::ExtractorContext;
use ::tree_sitter::Node;

impl<'a> ExtractorContext<'a> {
    /// A re-export reads the source as written when the language's `re_export_as_written` asks (asked once per file);
    /// every other statement reads the pre-parsed source.
    pub(crate) fn import_source(&mut self, node: Node) -> &'a str {
        if node.kind() != "export_statement" || self.source_as_written == self.source {
            return self.source;
        }
        let as_written = match self.re_exports_as_written {
            Some(as_written) => as_written,
            None => {
                let as_written = self
                    .extractor
                    .hooks()
                    .re_export_as_written(self.source_as_written);
                self.re_exports_as_written = Some(as_written);
                as_written
            }
        };
        if as_written {
            self.source_as_written
        } else {
            self.source
        }
    }
}
