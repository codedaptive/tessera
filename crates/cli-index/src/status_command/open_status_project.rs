//! `open_status_project`: the one place `status` opens the index.

use ::tool_support::project::IndexedProject;
use std::path::Path;

/// Opens the index of the project at `root` for reading, as the tools open it. Every index open in `status` goes
/// through here, so a change of how the index is opened is one line.
pub(crate) fn open_status_project(root: &Path) -> Result<IndexedProject, String> {
    IndexedProject::open(root)
}
