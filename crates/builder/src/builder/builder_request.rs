//! `BuilderRequest`: a request from the server to the index builder (the fork's `BuilderRequest` in
//! `src/extensions/host/builder/protocol.ts`).

use serde::{Deserialize, Deserializer, Serialize};

/// One request, a JSON object `{ "id", "op", ...args }` on one line, answered by exactly one `BuilderReply` with the
/// same `id`. The fork's ops and field names are `ensure` (`projectPath`, `anchorRoot`), `caughtUp`, `sync`,
/// `release`, `drain` and `unfence` (`root`), and `fence` (`root`, `kind`). `seedWorktree` is the fork's op too, but
/// takes `projectPath` here where the fork's takes `root` (with `wait` and `automatic`). Tessera's `cleanUpQueue` and
/// `runMaintenance` ops are not the fork's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum BuilderRequest {
    /// Make the index that answers `project_path` ready: hold it, or queue its seed or cold build.
    /// `anchor_root` is the session anchor's root when the call came with one; it is data from the other side, so
    /// anything but a string reads as no anchor. The builder does not use it yet (the worktree-seed feature does).
    Ensure {
        id: u64,
        project_path: String,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "string_or_none")]
        anchor_root: Option<String>,
    },
    /// Seed the worktree `project_path` is in from its nearest indexed sibling worktree, an explicit request that
    /// never queues a cold build; the reply's result is its `SeedOutcome`.
    SeedWorktree { id: u64, project_path: String },
    /// Answer once the root's first catch-up sync has run (ok or failed); at once when the root is not held.
    CaughtUp { id: u64, root: String },
    /// Sync a held root at sync priority; the reply's result is `{ "filesChanged": n }`.
    Sync { id: u64, root: String },
    /// Let go of a root: stop its watcher, wait out its running job, close its index, free `writer.pid`.
    Release { id: u64, root: String },
    /// Take a rebuild lease on the root at once (4fdda779 protocol.ts:28-33). `kind` is IPC data read by
    /// `FenceKind::parse`: absent is `None` (an index fence); a present `null` stays `Some(Null)`, which is refused.
    Fence {
        id: u64,
        root: String,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "present_value")]
        kind: Option<serde_json::Value>,
    },
    /// Answer once no job running or waiting names the root, as its own or as a root it reads.
    Drain { id: u64, root: String },
    /// End the root's lease: answer once its jobs are done and its locks released.
    Unfence { id: u64, root: String },
    /// Tessera's own queue cleanup op, not the fork's; the reply's result is `{ "removed": n }`.
    CleanUpQueue { id: u64 },
    /// Run a lowest-priority maintenance window; the reply's result is its ordered `MaintenanceReport`.
    RunMaintenance { id: u64 },
}

/// The fork's `typeof request.anchorRoot === 'string'`: a string is kept, any other JSON value is no anchor.
fn string_or_none<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value.as_str().map(str::to_string))
}

/// A present field, `null` included, as its value: `Option`'s own reading would make a present `null` absent.
fn present_value<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<serde_json::Value>, D::Error> {
    serde_json::Value::deserialize(deserializer).map(Some)
}
