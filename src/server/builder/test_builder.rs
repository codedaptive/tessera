//! Test-only: a `ProjectBuilder` that records requests and supplies configured answers.

use super::ProjectEnsureOutcome;
use crate::sync::BuilderFreshness;
use std::sync::Mutex;

/// Every request in order, as `ensure <project_path> <anchor_root>`, `release <root>` and `stop`.
#[derive(Default)]
pub struct RecordingBuilder {
    pub asked: Mutex<Vec<String>>,
    pub outcome: Mutex<ProjectEnsureOutcome>,
    pub fresh: Mutex<Option<BuilderFreshness>>,
}
