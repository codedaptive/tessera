//! `BuilderService::start`: open the queue and start the service's threads.

use std::sync::Arc;

use super::poll_holds::poll_holds;
use super::run_jobs::run_jobs;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::{BuilderService, BuilderServiceOptions};
use crate::sync::{BuilderQueue, BuilderQueueError};

impl BuilderService {
    /// Opens the builder queue in `options.state_dir` (`BuilderQueue::open`: `Busy` while another live builder uses
    /// it or this process already holds it) and starts the job runner and the poll thread. A caller outside
    /// `run_builder` must hold the state folder's `builder.pid`; `run_builder` takes it before starting the service.
    /// The queue lease is short (3 s), and only `builder.pid` keeps a second builder process off a live builder's
    /// jobs once the lease lapses. The jobs a previous builder left run first, as the queue orders them; the roots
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
        Ok(BuilderService { shared, threads: vec![runner, poller] })
    }
}
