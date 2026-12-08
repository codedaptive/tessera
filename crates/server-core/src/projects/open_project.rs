//! One row of the open-project table.

use super::ProjectHandle;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

/// A project the table holds: its canonical root and data folder (together the row's key), its handle, when a
/// call last opened it, and whether the pin check called it pinned.
pub(super) struct OpenProject {
    pub(super) root: PathBuf,
    /// The data folder the index was opened from: None for the server's own (`code_graph_dir(root)`, from the
    /// process's `CODEGRAPH_DIR`), Some(name) for another folder name (`folder_key`).
    pub(super) folder: Option<String>,
    pub(super) handle: Arc<dyn ProjectHandle>,
    pub(super) used_at: Instant,
    /// The pin check's answer the last time `close_idle` asked it about this root since the row was last used;
    /// false until then. `next_due` reads it, so the idle closer does not wake for a row it was told to keep.
    pub(super) pinned: bool,
}
