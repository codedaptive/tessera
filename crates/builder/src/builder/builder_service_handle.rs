//! `BuilderService::handle`: answer one request.

use super::handle_request::handle_request;
use super::{BuilderRequest, BuilderService};

impl BuilderService {
    /// Runs `request` on this thread and sends its one reply through `send` (see `handle_request`). An `ensure`
    /// waits at most the open wait for its hold; `caughtUp`, `sync` and `syncPaths` wait for their jobs.
    pub fn handle(&self, request: BuilderRequest) {
        handle_request(&self.shared, request);
    }
}
