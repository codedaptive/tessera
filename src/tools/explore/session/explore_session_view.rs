//! A deep-copy read view, never read from wire arguments.
use super::ExploreProjectState;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExploreSessionView {
    pub projects: Vec<ExploreProjectState>,
}
