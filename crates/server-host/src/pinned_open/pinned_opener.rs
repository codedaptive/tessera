//! The pinned opener's state (fork 4fdda779 pinned-open.ts:79-91).

use super::PinnedOpenerDeps;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Condvar, Mutex};

/// Opens every pinned root that has an index and is not open and held, one pass at a time (`pass`), until
/// `stop`.
pub struct PinnedOpener {
    pub(super) deps: Arc<dyn PinnedOpenerDeps>,
    pub(super) stopped: AtomicBool,
    // The pass in flight, so an overlapping call waits for it instead of starting a second one: two passes would
    // race to open the same root. `done` is signalled when a pass ends.
    pub(super) flight: Mutex<Flight>,
    pub(super) done: Condvar,
    // The last reason logged for each root. A root that stays unopenable is retried every pass, and one line a
    // minute about it would drown the log, so the same reason is not logged twice in a row for a root; a different
    // reason logs at once. The entry is dropped when the root opens or stops being pinned, so a later failure of
    // the same root logs again. Only the running pass touches it.
    pub(super) last_logged: Mutex<HashMap<PathBuf, String>>,
}

/// Whether a pass runs, which pass it is, and how many callers wait for it.
#[derive(Default)]
pub(super) struct Flight {
    pub(super) running: bool,
    // Counts finished passes, so a waiter returns when the pass it waited for ends even if another starts at once.
    pub(super) generation: u64,
    pub(super) waiting: usize,
}
