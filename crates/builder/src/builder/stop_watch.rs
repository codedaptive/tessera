//! `stop_watch`: stop a hold's watcher once nothing else has it.

use std::sync::Arc;
use std::time::Duration;

use super::service_shared::ServiceShared;
use ::watch_sync::WatchSync;

/// How long the wait for another handle sleeps between tries: a re-arm holds one for the moment of a watcher start,
/// and announces when it lets go, so this only bounds a missed wake-up.
const RECHECK: Duration = Duration::from_millis(10);

/// Stops `watch` (its watcher and its driver, waiting for both; see `WatchSync::stop`) once it is the last handle: a
/// re-arm running on a request thread (`rearm_watch`) holds another until it ends. Called with the service's lock
/// released, since stopping waits for the driver, which may be waiting on the service.
pub(super) fn stop_watch(shared: &ServiceShared, watch: Arc<WatchSync>) {
    let mut watch = watch;
    loop {
        match Arc::try_unwrap(watch) {
            Ok(mut last) => return last.stop(),
            Err(shared_watch) => {
                watch = shared_watch;
                drop(shared.wait(shared.lock(), RECHECK));
            }
        }
    }
}
