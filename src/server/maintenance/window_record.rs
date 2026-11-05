//! One completed maintenance window and its builder outcomes.

use crate::sync::MaintenanceStep;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowRecord {
    pub started_at: u64,
    pub finished_at: u64,
    pub steps: Vec<MaintenanceStep>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}
