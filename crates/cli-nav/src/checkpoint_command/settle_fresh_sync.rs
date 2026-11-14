//! `settle_fresh_sync`: after the answer, wait for a sync still running at the `--fresh` bound (fork 4fdda779
//! cli.ts:165-187, finishFreshWait).

use super::fresh_sync_failure::FreshSyncFailure;
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

/// Waits up to `cap_ms` for the sync's outcome; an outcome, or a sync thread that is gone, writes nothing. Past the
/// cap the sync is left running and one line on `err` says the process exits. `ran_in_process` is read then, once
/// the round has had the whole cap to fall back: unset, the sync keeps running in the server's index builder; set,
/// the in-process sync's index is not closed.
pub(crate) fn settle_fresh_sync(
    settled: Receiver<Result<(), FreshSyncFailure>>,
    cap_ms: u64,
    ran_in_process: &AtomicBool,
    err: &mut dyn Write,
) {
    if let Err(RecvTimeoutError::Timeout) = settled.recv_timeout(Duration::from_millis(cap_ms)) {
        let rest = if ran_in_process.load(Ordering::SeqCst) {
            "exiting without closing the index, so the files it did not reach are left for the next sync."
        } else {
            "exiting; the sync keeps running in the CodeGraph server's index builder."
        };
        // The answer is already out and the process is about to exit; a failed stderr write changes neither.
        let _ = writeln!(
            err,
            "The sync started by --fresh is still running after CODEGRAPH_FRESH_SETTLE_TIMEOUT_MS ({cap_ms} ms); \
             {rest}"
        );
    }
}
