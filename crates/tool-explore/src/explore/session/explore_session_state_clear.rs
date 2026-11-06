//! Forget one session's history.
use super::ExploreSessionState;
impl ExploreSessionState {
    pub fn clear(&mut self) {
        self.projects.clear();
    }
}
