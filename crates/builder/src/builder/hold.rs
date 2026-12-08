//! `Hold`: one root's index, in one folder, that the builder holds (the fork's `Hold` in `src/extensions/host/builder/holder.ts`).

use std::sync::Arc;

use super::hold_phase::HoldPhase;
use super::BuilderFreshness;
use ::store::Store;
use ::watch_sync::WatchSync;
use ::search::search::corpus::SearchWriter;

/// A held root: its index open for writing (`store`) with its search sidecar's writer (`search`), `writer.pid` this
/// process's (`owner`), and the watcher whose change sets queue `watch-sync` jobs (`watch`). Keyed in the service by
/// its canonical root and its index folder (`HoldKey`), which are also the root and folder its jobs are queued under.
/// A `WatchSync` stops its threads when its last
/// handle is dropped, which waits for the driver, so a hold with a watcher is never dropped under the service's lock:
/// `release_root` and `stop` take the watcher out first and stop it with the lock released (`stop_watch`).
pub(super) struct Hold {
    /// Tells this hold from a later hold of the same root, so a job or a waiter of a released one never acts on it.
    pub(super) generation: u64,
    pub(super) phase: HoldPhase,
    pub(super) store: Option<Arc<Store>>,
    /// The search sidecar writer of `store`, opened before the hold's first sync write (`take_hold_search`, with
    /// `open_hold_search`) and kept for the next; a sync job takes it out while it runs. Dropped, closing it, when the
    /// hold is released or a failed sidecar call made the builder discard the sidecar (`settle_search`).
    pub(super) search: Option<SearchWriter>,
    /// Shared so a re-arm can run with the service's lock released (`rearm_watch`).
    pub(super) watch: Option<Arc<WatchSync>>,
    pub(super) owner: bool,
    /// A release has begun: no new job is queued for the hold, and the jobs still queued refuse to run.
    pub(super) closed: bool,
    /// The first catch-up has run ok; a root another process owns counts as caught up.
    pub(super) caught_up: bool,
    /// The first catch-up failed for good or could not be queued: the next `ensure` of the root queues it
    /// again (`queue_owed_catch_up`).
    pub(super) catch_up_owed: bool,
    /// The last freshness pushed, so an unchanged state is not pushed again.
    pub(super) last_pushed: Option<BuilderFreshness>,
}

impl Hold {
    /// A hold whose `open` job has just been queued.
    pub(super) fn opening(generation: u64) -> Hold {
        Hold {
            generation,
            phase: HoldPhase::Opening,
            store: None,
            search: None,
            watch: None,
            owner: false,
            closed: false,
            caught_up: false,
            catch_up_owed: false,
            last_pushed: None,
        }
    }
}
