//! What the machine server keeps of its housekeeping and its pinned opener.

use crate::housekeeping::HousekeepingTimer;
use crate::pinned_open::PinnedOpener;
use std::sync::Arc;

/// The machine server's housekeeping (fork 4fdda779 engine.ts:105-156), made by `DaemonHousekeeping::start`.
pub(super) struct DaemonHousekeeping {
    /// Present only with a builder: it is what opens a pinned root.
    pub(super) opener: Option<Arc<PinnedOpener>>,
    /// One housekeeping pass, as the timer runs it and `Daemon::housekeeping_tick` runs it on demand.
    pub(super) pass: Arc<dyn Fn() + Send + Sync>,
    /// None when CODEGRAPH_HOUSEKEEPING_INTERVAL_MS is 0.
    pub(super) timer: Option<HousekeepingTimer>,
}
