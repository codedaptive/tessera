//! `GoScopes::clear`.

use super::GoScopes;

impl GoScopes {
    /// Forgets every file's index, so the next lookup reads the file again (the fork drops its per-context memo with
    /// the context, `src/resolution/name-matcher.ts:3408-3411`).
    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }
}
