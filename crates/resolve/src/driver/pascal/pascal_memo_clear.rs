//! `PascalMemo::clear`.

use super::PascalMemo;

impl PascalMemo {
    /// Forgets every index and answer, so the next reference reads the files again (the fork's
    /// `clearPascalScopeMemos`, pascal-scope.ts:688-691).
    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }
}
