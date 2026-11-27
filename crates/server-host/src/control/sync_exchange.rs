//! `sync_exchange`: the sync request on a connection whose server hello has been read.

use super::index_write_reply::index_write_reply;
use super::SyncRouteOutcome;
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::Path;

/// The answer when the connection ends, or sends what is not JSON, before the sync's reply: the sync may have
/// run or still be running, so it is a failure, never a reason to sync in process.
const CLOSED_EARLY: &str = "the CodeGraph server closed the connection before the sync finished";

/// Sends one `codegraph/indexWrite` `{op: "sync", root}` request with id `"sync"` and reads its reply
/// (`index_write_reply`). A `routed: true` result is `Synced`; `routed: false` is `NotRouted` with the server's
/// reason; an error named `LockUnavailableError` in `data.errorName` is `LockContended`, any other error `Failed`,
/// each with the error's message; no reply is `Failed` (`CLOSED_EARLY`).
pub(crate) fn sync_exchange(reader: impl BufRead, writer: impl Write, root: &Path) -> SyncRouteOutcome {
    match index_write_reply(reader, writer, "sync", root) {
        Some(reply) => outcome_of(&reply),
        None => SyncRouteOutcome::Failed(CLOSED_EARLY.to_string()),
    }
}

fn outcome_of(reply: &Value) -> SyncRouteOutcome {
    if let Some(error) = reply.get("error") {
        let message = error["message"].as_str().unwrap_or_default().to_string();
        return match error["data"]["errorName"].as_str() {
            Some("LockUnavailableError") => SyncRouteOutcome::LockContended(message),
            _ => SyncRouteOutcome::Failed(message),
        };
    }
    let result = &reply["result"];
    if result["routed"] == json!(true) {
        return SyncRouteOutcome::Synced;
    }
    let reason = result["reason"].as_str().unwrap_or("the server did not route the sync");
    SyncRouteOutcome::NotRouted(reason.to_string())
}
