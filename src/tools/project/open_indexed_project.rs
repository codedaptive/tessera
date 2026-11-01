//! `open_indexed_project`: the server's project opener for indexed projects.

use std::path::Path;
use std::sync::Arc;

use crate::server::projects::ProjectHandle;

use super::indexed_project::IndexedProject;
use super::with_indexed_project::remember_indexed_project;

/// Open the project at the canonical `root` the server's open-project table passes (`IndexedProject::open`) as the
/// table's handle: `Arc::new(open_indexed_project)` is a `server::projects::ProjectOpener`. Which root a call is
/// answered from is the caller's decision; this opens the one it is given. The error is the answer to the call.
pub fn open_indexed_project(root: &Path) -> Result<Arc<dyn ProjectHandle>, String> {
    let project = Arc::new(IndexedProject::open(root)?);
    remember_indexed_project(&project);
    Ok(project)
}
