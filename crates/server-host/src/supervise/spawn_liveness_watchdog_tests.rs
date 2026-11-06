use super::spawn_liveness_watchdog;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[test]
fn a_heartbeat_that_keeps_coming_is_left_alone() {
    let (fired, heard) = channel();
    // A beat every 100 ms against a 500 ms timeout: as the real 2 s against 60 s, far apart.
    spawn_liveness_watchdog(
        Duration::from_millis(500),
        || {},
        move |_| {
            let _ = fired.send(());
        },
    );
    assert!(heard.recv_timeout(Duration::from_millis(1500)).is_err());
}

#[test]
fn a_heartbeat_stuck_on_the_shared_state_is_reported_once() {
    let shared = Arc::new(Mutex::new(()));
    let held = shared.lock().unwrap();
    let (fired, heard) = channel();
    let timeout = Duration::from_millis(100);
    let beat = {
        let shared = shared.clone();
        move || drop(shared.lock())
    };
    spawn_liveness_watchdog(timeout, beat, move |stalled| {
        fired.send(stalled).unwrap();
    });
    let stalled = heard.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(stalled > timeout, "{stalled:?}");
    assert!(heard.recv_timeout(Duration::from_millis(300)).is_err());
    drop(held);
}
