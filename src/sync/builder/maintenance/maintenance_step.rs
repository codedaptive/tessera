//! `MaintenanceStep`: one maintenance job's place and result in its window.

use serde::{Deserialize, Serialize};

use super::StepOutcome;

/// The job kind's wire name and outcome, with an index root only for a WAL truncate step.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaintenanceStep {
    pub step: String,
    pub root: Option<String>,
    pub outcome: StepOutcome,
}
