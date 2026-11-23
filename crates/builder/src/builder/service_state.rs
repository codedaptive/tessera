//! `ServiceState`: what the builder service decides by, behind its one lock.

use std::collections::{HashMap, HashSet};

use super::hold::Hold;
use super::job_outcome::JobOutcome;
use super::maintenance::StepOutcome;
use super::RebuildFences;
use crate::{BuilderQueue, JobKind};

/// The queue, the rebuild fences, the held roots by canonical root, the roots whose seed or cold build is queued or
/// running (the fork's `BuilderSeedHost.cold`) or whose abandoned index is being discarded, those being discarded,
/// those whose build failed in this builder (not built again until it restarts), and the finished jobs someone waits
/// on.
pub(super) struct ServiceState {
    pub(super) queue: BuilderQueue,
    /// This service's rebuild leases, under the same lock as the queue whose jobs they track.
    pub(super) fences: RebuildFences,
    pub(super) holds: HashMap<String, Hold>,
    pub(super) building: HashSet<String>,
    /// The roots whose abandoned index `discard_abandoned_root` is discarding (each also in `building`): a `fence`
    /// of one waits until the discard has ended, since the discard takes and releases its `rebuild.pid` under this
    /// process's pid, which the fence would take as its own.
    pub(super) discarding: HashSet<String>,
    pub(super) failed_builds: HashSet<String>,
    /// The keys of cold builds queued for a plain directory (no git at or above the root when queued), taken out by
    /// the job's start under the key it was queued with (`cold_build_job`). In memory only, so a job queued by an
    /// earlier builder is re-checked as not plain.
    pub(super) plain_cold_builds: HashSet<String>,
    /// How many callers wait on each job id (`await_job`); only those jobs' outcomes are kept.
    pub(super) waiters: HashMap<String, usize>,
    /// Outcomes of finished jobs with waiters, until the last of them has taken it.
    pub(super) outcomes: HashMap<String, JobOutcome>,
    /// Step results by job id, retained with the job outcome while any waiter remains.
    pub(super) maintenance: HashMap<String, StepOutcome>,
    pub(super) next_generation: u64,
    /// `stop` was called: no job is leased any more, and every waiter gives up.
    pub(super) stopping: bool,
    /// The first stop owns teardown; later stops, including Drop, do nothing.
    pub(super) stopped: bool,
    /// The job runner's thread has left its loop.
    pub(super) runner_done: bool,
    /// Test support: stop's teardown thread has done its work; set as its last act, then announced.
    #[cfg(any(test, feature = "test-support"))]
    pub(super) teardown_done: bool,
}

impl ServiceState {
    /// A state over `queue`, with every seed and cold build a previous builder left queued counted as building.
    pub(super) fn new(queue: BuilderQueue) -> ServiceState {
        let left = queue.state();
        let building = left
            .running
            .iter()
            .chain(&left.waiting)
            .filter(|job| job.kind.is_cold() || job.kind == JobKind::Seed)
            .map(|job| job.root.clone())
            .collect();
        ServiceState {
            queue,
            fences: RebuildFences::default(),
            holds: HashMap::new(),
            building,
            discarding: HashSet::new(),
            failed_builds: HashSet::new(),
            plain_cold_builds: HashSet::new(),
            waiters: HashMap::new(),
            outcomes: HashMap::new(),
            maintenance: HashMap::new(),
            next_generation: 1,
            stopping: false,
            stopped: false,
            runner_done: false,
            #[cfg(any(test, feature = "test-support"))]
            teardown_done: false,
        }
    }

    /// The hold of `key` when it is still the one of `generation`.
    pub(super) fn hold_mut(&mut self, key: &str, generation: u64) -> Option<&mut Hold> {
        self.holds.get_mut(key).filter(|hold| hold.generation == generation)
    }

    /// Whether the hold of `key` and `generation` still takes writes: not released, this process's to write, and the
    /// service not stopping.
    pub(super) fn is_live(&self, key: &str, generation: u64) -> bool {
        !self.stopping
            && self
                .holds
                .get(key)
                .is_some_and(|hold| hold.generation == generation && !hold.closed && hold.owner)
    }
}
