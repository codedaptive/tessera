//! The liveness watchdog.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Starts the liveness watchdog, the fork's main-thread watchdog in this process's terms: a heartbeat thread
/// calls `beat` (which must pass through the state every request needs: the open-project table, the proxy's
/// link) every `timeout / 5` (between 50 ms and 2 s), and a watcher thread calls `on_wedged` once, with how long
/// the heartbeat has been silent, when that exceeds `timeout`. A deadlock on that state stops the heartbeat and
/// leaves every request hanging forever, with no other way out; the caller kills the process so a fresh one can
/// start. Never fires on real work, which never holds that state for anywhere near the timeout.
pub fn spawn_liveness_watchdog(
    timeout: Duration,
    beat: impl Fn() + Send + 'static,
    on_wedged: impl FnOnce(Duration) + Send + 'static,
) {
    let every = (timeout / 5).clamp(Duration::from_millis(50), Duration::from_secs(2));
    let start = Instant::now();
    let last = Arc::new(AtomicU64::new(0));
    let beaten = last.clone();
    std::thread::spawn(move || loop {
        beat();
        beaten.store(start.elapsed().as_millis() as u64, Ordering::SeqCst);
        std::thread::sleep(every);
    });
    std::thread::spawn(move || loop {
        std::thread::sleep(every);
        let now = start.elapsed().as_millis() as u64;
        let silent = Duration::from_millis(now.saturating_sub(last.load(Ordering::SeqCst)));
        if silent > timeout {
            on_wedged(silent);
            return;
        }
    });
}
