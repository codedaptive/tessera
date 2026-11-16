//! `Engine::is_pinned_open` (fork 4fdda779 engine.ts:174, tools.ts:3139-3145).

use super::Engine;
use ::shared::git::canonical_with_missing_tail;
use std::path::Path;

impl Engine {
    /// True when the table holds `root` (any spelling: it is keyed by its canonical root) AND the builder reports
    /// a hold on it (`freshness` is Some). Open alone is not enough: a root opened after `ensure` answered none
    /// is open but neither watched nor synced, so the pinned opener asks the builder again. Without a builder
    /// nothing is held, so this is false.
    pub fn is_pinned_open(&self, root: &Path) -> bool {
        let canonical = canonical_with_missing_tail(root);
        self.projects.roots().contains(&canonical)
            && self.builder.as_ref().is_some_and(|builder| builder.freshness(root).is_some())
    }
}
