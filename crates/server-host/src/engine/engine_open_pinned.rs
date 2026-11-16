//! `Engine::open_pinned` (fork 4fdda779 engine.ts:164-185, tools.ts:3159-3162).

use super::Engine;
use crate::builder::ProjectEnsureOutcome;
use ::server_core::protocol::building_note::building_note;
use std::path::Path;

impl Engine {
    /// Opens `root` for the pinned opener the way a tool call that names it would, with no session: the builder
    /// takes its hold first (`ensure`, with `root` as its own anchor), then the table opens the row. Err when there
    /// is no builder, when the builder answers that it is building (the building note a call would get), or with
    /// the table's message when it cannot open (as when the server is shutting down). If the open fails, no table
    /// row exists to release the hold later, so it is released at once.
    pub fn open_pinned(&self, root: &Path) -> Result<(), String> {
        let builder = self.builder.as_deref().ok_or_else(|| "The server has no index builder.".to_string())?;
        if let ProjectEnsureOutcome::Building { root: building } = builder.ensure(root, root) {
            return Err(building_note(&building));
        }
        if let Err(err) = self.projects.open(root) {
            builder.release(root);
            return Err(err);
        }
        Ok(())
    }
}
