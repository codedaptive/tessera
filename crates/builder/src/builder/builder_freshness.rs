//! `BuilderFreshness`: a held root's watcher state, for the server's stale-result notices.

use serde::{Deserialize, Serialize};

/// The fork's `BuilderFreshness` (`src/extensions/host/builder/client.ts`), pushed to the server whenever it
/// changes: whether the root is watched, why auto-sync is off when it is (`null` when fine), whether a re-armed
/// watcher still owes its full catch-up, and the root-relative files changed on disk that no sync has covered yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuilderFreshness {
    /// The canonical root.
    pub root: String,
    pub watching: bool,
    pub degraded_reason: Option<String>,
    pub recovering: bool,
    pub pending_files: Vec<String>,
}
