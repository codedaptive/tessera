use std::time::Duration;

use super::WatchOptions;
use crate::extract::ScanConfig;

#[test]
fn two_second_debounce_and_zero_config_settings() {
    let options = WatchOptions::default();
    assert_eq!(options.debounce, Duration::from_millis(2000));
    assert_eq!((options.scan_config)(), ScanConfig::default());
    assert!(options.on_degraded.is_none());
    assert!(options.probe.env.is_none() && options.probe.is_wsl.is_none());
}
