//! Lifecycle notes remembered by an engine for paths whose builder could not supply an index.

use crate::server::builder::UnbuiltDirectory;
use std::collections::HashMap;
use std::path::PathBuf;

/// Both maps share one lock so replacing one kind of guidance also removes the other atomically.
/// Each map is bounded independently by the protocol's `insert_bounded` when an outcome is recorded.
#[derive(Default)]
pub(crate) struct BuilderGuidance {
    pub(crate) unseeded_worktrees: HashMap<PathBuf, PathBuf>,
    pub(crate) unbuilt_directories: HashMap<PathBuf, UnbuiltDirectory>,
}
