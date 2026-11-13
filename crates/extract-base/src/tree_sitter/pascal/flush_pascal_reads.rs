//! The end-of-file pass over the bare Pascal names read in expressions (the fork's flushPascalReads,
//! tree-sitter.ts:9903-9909).

use super::super::ExtractorContext;

impl ExtractorContext<'_> {
    /// Each held read becomes a reference unless the file assigns to its name in a routine of the same class
    /// (`assigned`), which shows it is a variable there; the held reads are emptied.
    pub(crate) fn flush_pascal_reads(&mut self) {
        for read in std::mem::take(&mut self.pascal.reads) {
            if !self.pascal.assigned.get(&read.scope).is_some_and(|names| names.contains(&read.name)) {
                self.result.unresolved_references.push(read.reference);
            }
        }
    }
}
