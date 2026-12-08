//! Asking the running server's builder to sync one worktree.

use super::first_server_connection::first_server_connection;
use super::index_write_reply::index_write_reply;
use crate::daemon::ServerPaths;
use ::builder::SyncAnswer;
use serde_json::{json, Value};
use std::io::BufReader;
use std::path::Path;
use std::time::Duration;

/// The answer when the connection ends, or sends what is not JSON, before the sync's reply: the sync may have run
/// or still be running, so it is a failure, never a reason to sync again in process.
const CLOSED_EARLY: &str = "the CodeGraph server closed the connection before the sync finished";

/// The answer when the server routed the sync but its `sync` is not a `SyncAnswer`.
const NOT_AN_ANSWER: &str = "the CodeGraph server's sync reply is not a sync answer";

/// Asks the server of `paths`' state dir to sync `root` through its builder: the first candidate socket whose
/// protocol-1 hello comes within `hello_timeout` (`first_server_connection`) carries one `codegraph/indexWrite`
/// `{op: "sync", root}` request (`index_write_reply`); the sync itself has no timeout. None when no candidate
/// answered, the server did not route the sync (`routed: false`), or it routed it with no `sync` (another process
/// owns the root): the caller syncs in process. Otherwise the builder's `SyncAnswer`, or Err with the error
/// reply's message, `NOT_AN_ANSWER` or `CLOSED_EARLY`.
pub fn request_project_sync(
    paths: &ServerPaths,
    root: &Path,
    hello_timeout: Duration,
) -> Option<Result<SyncAnswer, String>> {
    let stream = first_server_connection(paths, hello_timeout)?;
    match index_write_reply(BufReader::new(&stream), &stream, "sync", root) {
        Some(reply) => answer_of(reply),
        None => Some(Err(CLOSED_EARLY.to_string())),
    }
}

/// What one `codegraph/indexWrite` sync reply means for the caller, as `request_project_sync` says; the control
/// module's tests read replies through it.
pub(super) fn answer_of(mut reply: Value) -> Option<Result<SyncAnswer, String>> {
    if let Some(error) = reply.get("error") {
        return Some(Err(error["message"].as_str().unwrap_or_default().to_string()));
    }
    if reply["result"]["routed"] != json!(true) {
        return None;
    }
    let sync = reply["result"]["result"].get_mut("sync")?.take();
    Some(serde_json::from_value(sync).map_err(|_| NOT_AN_ANSWER.to_string()))
}
