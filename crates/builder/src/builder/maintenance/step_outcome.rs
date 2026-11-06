//! `StepOutcome`: the recorded result of one maintenance step.

use serde::{Deserialize, Serialize};

/// A completed step, a failed step, or a step whose required public seam is not available.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StepOutcome {
    Done(String),
    Failed(String),
    NotAvailable(String),
}
