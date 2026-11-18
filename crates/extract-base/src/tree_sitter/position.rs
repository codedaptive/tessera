//! Convert a zero-based native row and absolute UTF-8 byte offset of the source to a one-based line and zero-based UTF-16 column.

use super::ExtractorContext;

impl ExtractorContext<'_> {
    pub fn position(&self, row: usize, byte: usize) -> (u32, u32) {
        (
            u32::try_from(row + 1).unwrap_or(u32::MAX),
            ::kernel::textutil::col16(self.source, &self.line_starts, row, byte),
        )
    }
}
