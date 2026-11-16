//! `Engine::open_pinned` (fork 4fdda779 engine.ts:164-185, tools.ts:3159-3162).

use super::Engine;
use crate::builder::ProjectEnsureOutcome;
use ::server_core::protocol::building_note::building_note;
use std::path::Path;

impl Engine {
    /// Opens `root` for the pinned opener the way a tool call that names it would, with no session: the builder
    /// is asked to hold it (`ensure`, with `root` as its own anchor), then the table opens it. Err when there is no
    /// builder, when the builder answers that it is building (the building note a call would get), or with the
    /// table's message when it cannot open (as when the server is shutting down). A failed open after `ensure`
    /// answered lets the builder go of the root at once, since its hold may already be taken and no table row will
    /// release it. The fork does not: its failed open (tools.ts:3012 in `awaitProjectGate`, :2991-3025) caches no
    /// row, and only a cached row's release drops the builder's hold (engine.ts:318-322, reached from
    /// tools.ts:3044-3074 and :3190-3214), so there the hold stays until the builder stops or a later open of the
    /// root is released.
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
