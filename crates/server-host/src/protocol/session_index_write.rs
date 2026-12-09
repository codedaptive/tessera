//! `Session::index_write`: the `codegraph/indexWrite` request.

use super::sync_answer::sync_answer;
use super::Session;
use crate::builder::ProjectBuilder;
use ::builder::{SeedOutcome, SyncAnswer};
use ::host_lock::writer::{read_writer_lock, writer_lock_held_message, writer_pid_path, WRITER_LOCK_FILE};
use ::server_core::protocol::ErrorCode;
use ::watch_sync::WatchSyncError;
use serde_json::{json, Value};
use std::path::Path;

/// The fork's index-write ops; this server routes `sync` and `seed` and answers the others as not routed.
const FORK_OPS: [&str; 6] = ["init", "index", "reindex", "sync", "seed", "release"];

impl Session {
    /// The `result` of `codegraph/indexWrite {op, root}`, or the error to reply with (code, message, and the
    /// `errorName` for `data` when the error has one). As the fork's `handleIndexWrite`, a session that is not the
    /// codegraph CLI's control connection is refused first, invalid request ("codegraph/indexWrite is only for
    /// the codegraph CLI"), before any param is read. Params are then checked in the fork's order, each failure
    /// invalid params with no name: an `op` missing, not a string or not one of the fork's ("Unknown op:
    /// <op>", `undefined` when missing); then a missing, non-string or blank `root` ("Missing root"); then a
    /// `root` that is not absolute ("The root must be an absolute path: <root>"). A fork op other than `sync` or
    /// `seed` is not routed, and an engine with no builder routes neither. A `sync` goes to the engine's builder
    /// as `held_sync` says, which queues it and answers when done (the request waits with it, with no timer), and
    /// `sync_answer` gives the reply. A root another writer process owns is the error naming that writer, worded
    /// by `writer_lock_held_message` from the root's writer lock in the server's index folder for it (the
    /// builder's answer carries no message for it). A `seed` goes to the builder the same way and
    /// its outcome is the routed result, a failed one too; a builder that cannot help (stopped) is not routed. It
    /// is answered only on the codegraph CLI's control connection, and its `root` is still not checked against an
    /// anchor.
    pub(super) fn index_write(
        &self,
        params: Option<&Value>,
    ) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
        if !self.control_client {
            let message = "codegraph/indexWrite is only for the codegraph CLI".to_string();
            return Err((ErrorCode::InvalidRequest, message, None));
        }
        let invalid = |message: String| Err((ErrorCode::InvalidParams, message, None));
        let op = match params.and_then(|p| p.get("op")) {
            Some(Value::String(op)) if FORK_OPS.contains(&op.as_str()) => op.as_str(),
            Some(Value::String(op)) => return invalid(format!("Unknown op: {op}")),
            Some(other) => return invalid(format!("Unknown op: {other}")),
            None => return invalid("Unknown op: undefined".to_string()),
        };
        let root = match params.and_then(|p| p.get("root")).and_then(Value::as_str) {
            Some(root) if !root.trim().is_empty() => root,
            _ => return invalid("Missing root".to_string()),
        };
        if !Path::new(root).is_absolute() {
            return invalid(format!("The root must be an absolute path: {root}"));
        }
        if !matches!(op, "sync" | "seed") {
            return Ok(json!({"routed": false, "reason": "this server routes only sync and seed"}));
        }
        let Some(builder) = &self.engine.builder else {
            return Ok(json!({"routed": false, "reason": "the server has no index builder"}));
        };
        if op == "seed" {
            return Ok(seed_answer(builder.seed(Path::new(root))));
        }
        let root = Path::new(root);
        let held_by = || {
            let existing = read_writer_lock(root, WRITER_LOCK_FILE);
            writer_lock_held_message(existing.as_ref(), &writer_pid_path(root, WRITER_LOCK_FILE))
        };
        sync_answer(held_sync(builder.as_ref(), root), &held_by)
    }
}

/// `ProjectBuilder::sync` on `root`; when the builder does not hold the root, it is asked to hold it
/// (`ensure` anchored at the root itself) and the sync is asked once more, and that second answer stands, a
/// `NotHeld` included. Any other first answer stands as it is.
fn held_sync(builder: &dyn ProjectBuilder, root: &Path) -> Option<Result<Option<SyncAnswer>, WatchSyncError>> {
    match builder.sync(root) {
        Some(Err(WatchSyncError::NotHeld(_))) => {
            builder.ensure(root, root);
            builder.sync(root)
        }
        first => first,
    }
}

/// The `result` of a routed seed for `ProjectBuilder::seed`'s answer: the builder's outcome, `Failed` included,
/// since the builder answers a failed seed as a result; `None` (the builder cannot help, e.g. stopped) is not
/// routed.
fn seed_answer(outcome: Option<SeedOutcome>) -> Value {
    match outcome {
        Some(outcome) => json!({"routed": true, "result": outcome}),
        None => json!({"routed": false, "reason": "the index builder is not running"}),
    }
}
