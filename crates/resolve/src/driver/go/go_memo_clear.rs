//! `GoMemo::clear`.

use super::GoMemo;

impl GoMemo {
    /// Forgets every package lookup, scope index, qualification and package clause, so the next reference reads the files again.
    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }
}
