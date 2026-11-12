//! `BuilderService::start`: open the queue and start the service's threads.

use std::sync::{Arc, Mutex};

use super::poll_holds::poll_holds;
use super::run_jobs::run_jobs;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::{BuilderService, BuilderServiceOptions};
use crate::BuilderQueue;
use crate::BuilderQueueError;

impl BuilderService {
    /// Opens the builder queue in `options.state_dir` (`BuilderQueue::open`: `Busy` while another live builder uses
    /// it or this process already holds it) and starts the job runner and the poll thread. A caller outside
    /// `run_builder` must hold the state folder's `builder.pid` while jobs run. `run_builder` takes it before start
    /// and removes it after bounded stop: a job surviving that return has only the short (3 s) queue lease against
    /// another process, and the Kit's same-process open guard. The jobs a previous builder left run first; the roots
    /// of its cold builds answer `building` until they ran. Holds nothing yet: the server's `ensure` calls ask for
    /// each root.
    pub fn start(options: BuilderServiceOptions) -> Result<BuilderService, BuilderQueueError> {
        let queue = BuilderQueue::open(&options.state_dir, options.clock.clone())?;
        let shared = Arc::new(ServiceShared::new(options, ServiceState::new(queue)));
        let spawn = |name: &str, body: fn(Arc<ServiceShared>)| {
            let shared = shared.clone();
            std::thread::Builder::new()
                .name(name.into())
                .spawn(move || body(shared))
                .map_err(|e| BuilderQueueError::Kit(format!("could not start the builder's {name} thread: {e}")))
        };
        let runner = spawn("tessera-builder-jobs", run_jobs)?;
        let poller = match spawn("tessera-builder-poll", poll_holds) {
            Ok(poller) => poller,
            Err(e) => {
                shared.lock().stopping = true;
                shared.notify();
                let _ = runner.join();
                return Err(e);
            }
        };
        Ok(BuilderService {
            shared,
            threads: Mutex::new(vec![runner, poller]),
            teardown: Mutex::new(None),
            #[cfg(any(test, feature = "test-support"))]
            teardown_joined: std::sync::OnceLock::new(),
        })
    }
}
