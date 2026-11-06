//! `BuilderClient::run_maintenance`: ask for one complete builder maintenance window.

use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::BuilderRequest;
use ::builder::MaintenanceReport;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// Waits for the window's ordered report, including failed and unavailable steps. There is no reply deadline:
    /// a window waits behind syncs and cold builds. A builder exit or stop still ends the RPC wait.
    pub fn run_maintenance(&self) -> Result<MaintenanceReport, WatchSyncError> {
        client_rpc(&self.shared, |id| BuilderRequest::RunMaintenance { id }, None)?
            .and_then(|result| serde_json::from_value(result).ok())
            .ok_or_else(|| WatchSyncError::Failed("the index builder's maintenance reply has no report".into()))
    }
}
