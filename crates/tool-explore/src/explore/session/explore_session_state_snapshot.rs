//! Detached state in least-recently-recorded order.
use super::{ExploreProjectState, ExploreSessionState};
impl ExploreSessionState {
    pub fn snapshot(&self) -> Vec<ExploreProjectState> {
        self.projects.iter().map(|(_, s)| s.clone()).collect()
    }
}
