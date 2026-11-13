//! `GoPackages::clear`.

use super::GoPackages;

impl GoPackages {
    /// Forgets everything read: modules, package directories, imports, lines and dot imports (the fork drops its Go
    /// memos with the resolver's caches, `src/resolution/index.ts:791-826` and `src/resolution/name-matcher.ts:26742`).
    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }
}
