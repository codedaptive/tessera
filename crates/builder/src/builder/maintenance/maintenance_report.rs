//! `MaintenanceReport`: the ordered results of one builder maintenance window.

use serde::{Deserialize, Serialize};

use super::MaintenanceStep;

/// Every step of one window, in execution order, including failures and unavailable steps.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaintenanceReport {
    pub steps: Vec<MaintenanceStep>,
}
