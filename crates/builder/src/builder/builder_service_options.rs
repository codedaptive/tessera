//! `BuilderServiceOptions`: what a builder service is started with.

use std::path::PathBuf;
use std::sync::Arc;

use super::{BuilderTimings, BuilderToServer, HousekeepingHook};
use crate::QueueClock;
use ::watch_sync::WatchSyncOptions;

/// The fork's `BuilderServiceOptions`, with the queue's state dir and clock, and Tessera's Kit release check.
#[derive(Clone)]
pub struct BuilderServiceOptions {
    /// The machine state folder: the queue file (`BUILDER_QUEUE_FILENAME`) is opened here.
    pub state_dir: PathBuf,
    /// Sends one message to the server (the process loop writes it as a line on stdout). Called from the service's
    /// threads, never with its lock held.
    pub send: Arc<dyn Fn(&BuilderToServer) + Send + Sync>,
    /// One line for `<state dir>/builder.log`, as given (`format_job_line` stamps it).
    pub job_log: Arc<dyn Fn(&str) + Send + Sync>,
    /// One diagnostic line (stderr).
    pub log: Arc<dyn Fn(&str) + Send + Sync>,
    /// The watch options for each held root's watcher (debounce, policy, callbacks); asked once per watcher.
    pub watch_options: Arc<dyn Fn() -> WatchSyncOptions + Send + Sync>,
    /// The maintenance Kit release check. Called without the service lock; tests supply a canned answer.
    pub kit_releases: Arc<dyn Fn() -> Result<String, String> + Send + Sync>,
    /// The builder's environment lookup: the value of one variable (`CODEGRAPH_NO_AUTO_SEED`, the cold-build delay
    /// knob), `None` when it is unset. Called without the service lock; tests supply a fake.
    pub env: Arc<dyn Fn(&str) -> Option<String> + Send + Sync>,
    /// The home directory roots are judged against (the unsafe-index-root and sensitive-path checks): `real_home()`
    /// in production, a temporary directory in tests. `None` when there is no home.
    pub home: Option<PathBuf>,
    pub timing: BuilderTimings,
    /// The queue's clock, and the stamp of each `builder.log` line.
    pub clock: Arc<dyn QueueClock>,
    /// The housekeeping sweep, kept and not called yet (see `HousekeepingHook`).
    pub housekeeping: Option<HousekeepingHook>,
}
