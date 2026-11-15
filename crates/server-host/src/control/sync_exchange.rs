//! `sync_exchange`: the sync request on a connection whose server hello has been read.

use super::SyncRouteOutcome;
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::Path;

/// The answer when the connection ends, or sends what is not JSON, before the sync's reply: the sync may have
/// run or still be running, so it is a failure, never a reason to sync in process.
const CLOSED_EARLY: &str = "the CodeGraph server closed the connection before the sync finished";

/// Sends the fork's control-client hello (`control: 1` and no launch directory: the CLI's control connection,
/// not a session; both the fork's server and this one accept index writes only on it) and one `codegraph/indexWrite`
/// `{op: "sync", root}` request with id `"sync"` on `writer`, then reads `reader` until the reply with that id,
/// skipping notifications (`codegraph/indexWriteEvent`) and other ids. No timeout: the builder queues the sync
/// behind its other work and answers when done. A `routed: true` result is `Synced`; `routed: false` is
/// `NotRouted` with the server's reason; an error named `LockUnavailableError` in `data.errorName` is
/// `LockContended`, any other error `Failed`, each with the error's message.
pub(crate) fn sync_exchange(reader: impl BufRead, mut writer: impl Write, root: &Path) -> SyncRouteOutcome {
    let hello = json!({"codegraph_client": 1, "control": 1, "pid": std::process::id(), "hostPid": null});
    let params = json!({"op": "sync", "root": root});
    let request = json!({"jsonrpc": "2.0", "id": "sync", "method": "codegraph/indexWrite", "params": params});
    if writeln!(writer, "{hello}\n{request}").and_then(|()| writer.flush()).is_err() {
        return SyncRouteOutcome::Failed(CLOSED_EARLY.to_string());
    }
    for line in reader.lines() {
        let Ok(Ok(reply)) = line.map(|l| serde_json::from_str::<Value>(&l)) else {
            break;
        };
        if reply.get("id") == Some(&json!("sync")) {
            return outcome_of(&reply);
        }
    }
    SyncRouteOutcome::Failed(CLOSED_EARLY.to_string())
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
