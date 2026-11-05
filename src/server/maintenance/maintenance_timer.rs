//! The background timer owns its window and the handle used to join or abandon it.

use super::MaintenanceWindow;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// Background polling thread and its stoppable maintenance window.
pub struct MaintenanceTimer {
    pub(super) window: Arc<MaintenanceWindow>,
    pub(super) thread: Mutex<Option<JoinHandle<()>>>,
}
