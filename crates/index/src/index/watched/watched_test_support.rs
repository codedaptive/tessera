//! Fixtures for the watched pool's unit tests: a hand-built pool and a `PoolEvents` that records each call.

use std::collections::BTreeMap;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use super::watched_pool::WatchedPool;
use super::watched_state::WatchedState;
use super::{PoolClock, PoolEvents, VirtualClock};

/// The value `Recorder::abandoned` hands over in an abandoned item's place.
pub(super) const ABANDONED: usize = 999;

/// A pool of `count` items and `window` with no thread started, nothing taken and nothing handed over.
pub(super) fn pool<T>(count: usize, window: usize, clock: Arc<dyn PoolClock>) -> Arc<WatchedPool<T>> {
    Arc::new(WatchedPool {
        state: Mutex::new(WatchedState {
            next: 0,
            delivered: 0,
            stop: false,
            ready: BTreeMap::new(),
            fresh: Vec::new(),
            slots: Vec::new(),
        }),
        room: Condvar::new(),
        changed: Condvar::new(),
        count,
        window,
        clock,
    })
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Seen {
    Budget(usize),
    Arrived(usize),
    Late(usize, Duration),
    Abandoned(usize, Duration),
}

/// Answers every `budget` with `budget` and logs each call with the clock's reading at it.
pub(super) struct Recorder {
    pub(super) clock: Arc<VirtualClock>,
    pub(super) budget: Option<Duration>,
    pub(super) log: Vec<(Seen, Duration)>,
}

impl Recorder {
    pub(super) fn new(clock: &Arc<VirtualClock>, budget: Option<Duration>) -> Self {
        Self { clock: Arc::clone(clock), budget, log: Vec::new() }
    }

    fn note(&mut self, seen: Seen) {
        let now = self.clock.now();
        self.log.push((seen, now));
    }
}

impl PoolEvents<usize> for Recorder {
    fn budget(&mut self, i: usize) -> Option<Duration> {
        self.note(Seen::Budget(i));
        self.budget
    }

    fn arrived(&mut self, i: usize) {
        self.note(Seen::Arrived(i));
    }

    fn late(&mut self, i: usize, budget: Duration) {
        self.note(Seen::Late(i, budget));
    }

    fn abandoned(&mut self, i: usize, after: Duration) -> usize {
        self.note(Seen::Abandoned(i, after));
        ABANDONED
    }

    fn take(&mut self, i: usize, _result: usize) -> bool {
        panic!("only run_watched_pool hands item {i} over");
    }
}
