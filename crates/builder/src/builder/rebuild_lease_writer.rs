//! `RebuildLease::writer` (4fdda779 fences.ts:75-77).

use super::RebuildLease;

impl RebuildLease {
    /// Whether a lease job took `writer.pid` for this lease (`note_writer`).
    pub(crate) fn writer(&self) -> bool {
        self.holds_writer
    }
}
