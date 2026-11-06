//! `CppBraceScopes::position_of`: the fork's `positionOf`.

use super::CppBraceScopes;

impl CppBraceScopes {
    /// The 1-based line and the 0-based UTF-16 column of `offset`.
    pub(crate) fn position_of(&self, offset: usize) -> (u32, u32) {
        let line = self.line_starts.partition_point(|&s| s <= offset).saturating_sub(1);
        let start = self.line_starts.get(line).copied().unwrap_or(0);
        (line as u32 + 1, offset.saturating_sub(start) as u32)
    }
}
