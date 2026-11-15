//! `route_sync`: one `--fresh` sync, routed to the machine server's builder first (fork 4fdda779 cli.ts:102-132;
//! extensions/host/builder/cli-route.ts, `openRoutedSync`).

use super::fresh_sync_failure::FreshSyncFailure;
use ::server_host::control::SyncRouteOutcome;
use std::path::Path;

/// Asks `route` to sync `root` through a running server's builder. `Synced` is done; `NoServer` and `NotRouted`
/// (no server answered, or it did not sync) run `in_process` instead. `LockContended` and `Failed` are the
/// server's answer and never fall back: another writer holds the lock, so the wait retries after a poll; or the
/// routed sync failed, possibly after it ran, so the wait ends.
pub(crate) fn route_sync(
    root: &Path,
    route: &dyn Fn(&Path) -> SyncRouteOutcome,
    in_process: &dyn Fn(&Path) -> Result<(), FreshSyncFailure>,
) -> Result<(), FreshSyncFailure> {
    match route(root) {
        SyncRouteOutcome::Synced => Ok(()),
        SyncRouteOutcome::NoServer | SyncRouteOutcome::NotRouted(_) => in_process(root),
        SyncRouteOutcome::LockContended(_) => Err(FreshSyncFailure::LockContended),
        SyncRouteOutcome::Failed(message) => Err(FreshSyncFailure::Failed(message)),
    }
}
