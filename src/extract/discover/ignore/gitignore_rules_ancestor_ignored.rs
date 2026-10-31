//! `GitignoreRules::ancestor_ignored`: whether a folder above a path is ignored.

use crate::extract::discover::GitignoreRules;

impl GitignoreRules {
    /// Whether any folder above `rel` is ignored by its own matching rule: the parent-first check `ignores` and
    /// `unignores` share.
    pub(in crate::extract::discover) fn ancestor_ignored(&self, rel: &str) -> bool {
        let path = rel.trim_end_matches('/');
        path.match_indices('/').any(|(at, _)| self.matcher.matched(&path[..at], true).is_ignore())
    }
}
