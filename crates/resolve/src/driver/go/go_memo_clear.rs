//! `GoMemo::clear`.

use super::GoMemo;

impl GoMemo {
    /// Forgets every memo (package lookups, scope indexes, qualifications, package clauses, alias targets, embeddings,
    /// package files, unread-file answers, assertion bindings, type specs, struct members, function type parameters and
    /// generic-file flags), so the next reference reads the files again.
    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }
}
