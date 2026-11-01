//! `BuilderService::stop`: let go of everything.

use std::time::{Duration, Instant};

use super::release_root::release_root;
use super::stop_watch::stop_watch;
use super::BuilderService;

impl BuilderService {
    /// The fork's `stop`: no job is leased any more and every waiter gives up; the job running gets `grace` to end
    /// (a cold build the server's exit interrupted is not thrown away at once); then every watcher is stopped and
    /// every hold released, except the hold a job still running past the grace works on: its index stays open and
    /// its locks stay taken until that job ends, and the next builder reclaims them once this process is gone. The
    /// jobs still waiting stay in the queue file, so the next builder runs them. The poll thread is joined, and the
    /// runner too when its job ended. Idempotent.
    pub fn stop(&mut self, grace: Duration) {
        let deadline = Instant::now() + grace;
        let mut state = self.shared.lock();
        state.stopping = true;
        self.shared.notify();
        while !state.runner_done && Instant::now() < deadline {
            state = self.shared.wait(state, deadline.saturating_duration_since(Instant::now()));
        }
        let busy = state.queue.state().running.map(|job| job.root);
        let roots: Vec<String> = state.holds.keys().filter(|key| Some(*key) != busy.as_ref()).cloned().collect();
        // Every watcher, the busy root's too, leaves the state here, so none is ever dropped with it.
        let watches: Vec<_> = state.holds.values_mut().filter_map(|hold| hold.watch.take()).collect();
        let runner_done = state.runner_done;
        drop(state);
        for watch in watches {
            stop_watch(&self.shared, watch);
        }
        if let Some(root) = &busy {
            self.shared.log(&format!("{root} is left held: its job is still running"));
        }
        for root in roots {
            release_root(&self.shared, &root);
        }
        let threads = std::mem::take(&mut self.threads);
        for (index, handle) in threads.into_iter().enumerate() {
            // The runner is the first thread; one still in its job is left to end on its own.
            if index > 0 || runner_done {
                let _ = handle.join();
            }
        }
    }
}
