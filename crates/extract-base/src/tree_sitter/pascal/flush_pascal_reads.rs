//! The end-of-file pass over the bare Pascal names read in expressions (tree-sitter.ts:9903-9909).

use super::super::ExtractorContext;

impl ExtractorContext<'_> {
    /// Does nothing: the walk records no bare reads in `self.pascal.reads` (`extract_pascal_parenless_name` records
    /// none), so there are none to pass on as references.
    pub(crate) fn flush_pascal_reads(&mut self) {}
}
