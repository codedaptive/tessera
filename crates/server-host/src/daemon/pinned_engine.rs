//! The machine server's engine as the pinned opener sees it (fork 4fdda779 engine.ts:164-185).

use crate::engine::Engine;
use std::path::PathBuf;
use std::sync::Arc;

/// The pinned opener's dependencies over one engine (`PinnedOpenerDeps`): its open path, its log, and the
/// registry under `state_dir` that lists the pinned roots.
pub(super) struct PinnedEngine {
    pub(super) engine: Arc<Engine>,
    pub(super) state_dir: PathBuf,
}
