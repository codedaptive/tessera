//! One row of the open-project table.

use super::ProjectHandle;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

/// A project the table holds: its canonical root, its handle, and when a call last opened it.
pub(super) struct OpenProject {
    pub(super) root: PathBuf,
    pub(super) handle: Arc<dyn ProjectHandle>,
    pub(super) used_at: Instant,
}
