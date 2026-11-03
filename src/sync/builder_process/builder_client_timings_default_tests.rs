use std::time::Duration;

use super::{BuilderClientTimings, BuilderProcessOptions};
use crate::sync::git::fake_git::temp_dir;

#[test]
fn the_forks_values_but_for_the_up_wait() {
    let timings = BuilderClientTimings::default();
    assert_eq!(timings.restart_min, Duration::from_millis(200));
    assert_eq!(timings.restart_max, Duration::from_secs(5));
    assert_eq!(timings.stable_run, Duration::from_secs(10));
    assert_eq!(timings.up_wait, Duration::from_secs(28));
    assert_eq!(timings.ensure_timeout, Duration::from_secs(120));
    assert_eq!(timings.stop_wait, Duration::from_secs(5));
}

#[test]
fn the_up_wait_covers_a_worst_case_backoff_and_a_dead_builders_lease() {
    let timings = BuilderClientTimings::default();
    let dir = temp_dir("client-timings");
    let process = BuilderProcessOptions::new(dir.to_path_buf());
    assert!(timings.up_wait > timings.restart_max + process.queue_busy_wait);
}
