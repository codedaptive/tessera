//! `run_jobs`: the job runner thread, one job at a time off the queue.

use std::sync::Arc;
use std::time::Duration;

use super::catch_job_panic::catch_job_panic;
use super::finish_job::finish_job;
use super::run_job::run_job;
use super::service_shared::ServiceShared;
use super::JobEvent;

/// How long the runner sleeps with nothing waiting: a queued job wakes it at once, so this only bounds a missed
/// wake-up.
const IDLE_RECHECK: Duration = Duration::from_secs(1);

/// The runner's loop until `stop`: lease the next ready job (SYNC before cold builds before maintenance,
/// `BuilderQueue::lease`), run it with the lock released (`run_job`), write its start and end into `builder.log`,
/// then finish it in the queue and wake its waiters (`finish_job`). A job that panics is caught (`catch_job_panic`)
/// and ends and finishes as `Failed` with the panic's message, and the runner goes on to the next job. With nothing
/// ready it sleeps until a job is queued or the first retry's backoff has passed (`BuilderQueue::ready_at`). A job
/// running when `stop` comes gets the stop's grace to end, then is left held.
pub(super) fn run_jobs(shared: Arc<ServiceShared>) {
    let mut state = shared.lock();
    while !state.stopping {
        let Some(job) = state.queue.lease() else {
            let now = shared.options.clock.now_ms();
            let wait = state
                .queue
                .ready_at()
                .map_or(IDLE_RECHECK, |at| Duration::from_millis(at.saturating_sub(now).max(1)));
            state = shared.wait(state, wait);
            continue;
        };
        drop(state);
        shared.job_line(&JobEvent::Start { kind: job.kind, root: job.root.clone() });
        let outcome = catch_job_panic(&job, || run_job(&shared, &job));
        let error = outcome.as_ref().err().map(|e| e.message().to_string());
        shared.job_line(&JobEvent::End { kind: job.kind, root: job.root.clone(), error });
        state = shared.lock();
        let notes = finish_job(&mut state, &job, outcome);
        shared.notify();
        if !notes.is_empty() {
            drop(state);
            notes.iter().for_each(|line| shared.log(line));
            state = shared.lock();
        }
    }
    state.runner_done = true;
    shared.notify();
}
