//! `BuilderClient::pid`: the builder child's pid.

use super::BuilderClient;

impl BuilderClient {
    /// The fork's `pid`: the running builder's pid, `None` while it restarts or after `stop`.
    pub fn pid(&self) -> Option<u32> {
        self.shared.lock().child.as_ref().map(|child| child.pid)
    }
}
