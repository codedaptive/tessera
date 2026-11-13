//! `with_cancel_mirror`: carry a run's stop flag into the extraction cancel token while the run's pool works.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use ::extract_base::ExtractCancel;

/// Bounds how late a stop reaches the files being extracted without busy waiting; the end of `run` wakes the
/// mirror at once (the same trade as builder-process's `watch_stop_signal`).
const POLL: Duration = Duration::from_millis(50);

/// Returns `run()`, with `token` set once `flag` is. Without a flag it only runs `run`. With one, a set flag sets
/// the token before `run` starts; while `run` works, a scoped thread checks the flag every `POLL` and sets the token
/// when it sees it set; when `run` returns the thread is told to end at once, and the flag is checked a last time.
/// When the OS refuses the thread, only the checks before and after `run` are made. The token is never cleared.
pub(crate) fn with_cancel_mirror<R>(flag: Option<&AtomicBool>, token: &ExtractCancel, run: impl FnOnce() -> R) -> R {
    let Some(flag) = flag else {
        return run();
    };
    let mirror = || {
        if flag.load(Ordering::SeqCst) {
            token.set();
        }
    };
    mirror();
    let value = std::thread::scope(|scope| {
        let (done, finished) = mpsc::channel::<()>();
        // A refused thread leaves the checks before and after `run`; `run` goes ahead either way.
        let _ = std::thread::Builder::new().name("tessera-index-cancel".into()).spawn_scoped(scope, move || loop {
            if flag.load(Ordering::SeqCst) {
                token.set();
                return;
            }
            if finished.recv_timeout(POLL) != Err(RecvTimeoutError::Timeout) {
                return;
            }
        });
        let value = run();
        drop(done);
        value
    });
    mirror();
    value
}
