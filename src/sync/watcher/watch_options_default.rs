//! `WatchOptions`' default.

use std::sync::Arc;
use std::time::Duration;

use super::WatchOptions;
use crate::extract::ScanConfig;
use crate::sync::WatchProbe;

/// The fork's default debounce.
const DEFAULT_DEBOUNCE: Duration = Duration::from_millis(2000);

impl Default for WatchOptions {
    fn default() -> WatchOptions {
        WatchOptions {
            debounce: DEFAULT_DEBOUNCE,
            scan_config: Arc::new(ScanConfig::default),
            on_degraded: None,
            on_seen: None,
            is_unchanged: None,
            probe: WatchProbe::default(),
        }
    }
}
