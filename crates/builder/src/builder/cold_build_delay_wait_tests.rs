use std::sync::mpsc;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use super::builder_test_support::idle_shared;
use super::cold_build_delay_wait::wait_cold_build_delay;

#[test]
fn a_stop_ends_the_wait_at_once() {
    let (shared, _) = idle_shared("cold-build-delay-stopping");
    shared.lock().stopping = true;
    // Returning from an hour-long wait is the proof: a stopping service is never held up by the knob.
    wait_cold_build_delay(&shared, Duration::from_secs(3600));
}

#[test]
fn the_wait_lasts_at_least_its_delay() {
    let (shared, _) = idle_shared("cold-build-delay-lasts");
    let started = Instant::now();
    wait_cold_build_delay(&shared, Duration::from_millis(20));
    // Proves the wait does not return early when nothing stops it; a lower bound only, so load cannot fail it.
    assert!(started.elapsed() >= Duration::from_millis(20), "{:?}", started.elapsed());
}

#[test]
fn a_stop_that_comes_during_the_wait_ends_it() {
    let (shared, _) = idle_shared("cold-build-delay-stop-during");
    let (entering_tx, entering_rx) = mpsc::channel();
    let (done_tx, done_rx) = mpsc::channel();
    let waiter = {
        let shared = Arc::clone(&shared);
        thread::spawn(move || {
            entering_tx.send(()).unwrap();
            wait_cold_build_delay(&shared, Duration::from_secs(3600));
            done_tx.send(()).unwrap();
        })
    };
    entering_rx.recv().unwrap();
    // Proves a stop wakes a running wait: only the stop and its notify can end an hour-long wait, so finishing is
    // the proof. The stop is set after the waiter's signal, so it usually lands while the waiter sits on the
    // condition; if it lands first, the wait sees it on entry.
    let mut state = shared.lock();
    state.stopping = true;
    drop(state);
    shared.notify();
    done_rx.recv().unwrap();
    waiter.join().unwrap();
}
