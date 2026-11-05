use super::process_slot::process_slot;
use std::sync::{mpsc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

// These tests exercise the same process-wide slot, so they must not interfere with each other.
static TEST_SERIAL: Mutex<()> = Mutex::new(());
// This is a hang guard, not a performance bound.
const HANG_GUARD: Duration = Duration::from_secs(60);

fn run_serial(test: impl FnOnce() + Send + 'static) {
    let (done, received) = mpsc::channel();
    thread::spawn(move || {
        let _serial = TEST_SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        test();
        done.send(()).unwrap();
    });
    // Also bounds waiting for the test serialization lock and any child thread join.
    received.recv_timeout(HANG_GUARD).unwrap();
}

#[test]
fn process_slot_recovers_after_a_panic_with_an_alone_guard() {
    run_serial(|| {
        let panicked = thread::spawn(|| {
            let _slot = process_slot(true);
            panic!("poison the alone slot");
        });
        assert!(panicked.join().is_err());

        drop(process_slot(true));
        drop(process_slot(false));
    });
}

#[test]
fn process_slot_shared_holders_coexist() {
    run_serial(|| {
        let slot = process_slot(false);
        let (acquired, received) = mpsc::channel();
        thread::spawn(move || {
            let _slot = process_slot(false);
            acquired.send(()).unwrap();
        });
        received.recv_timeout(HANG_GUARD).unwrap();
        drop(slot);
    });
}

#[test]
fn process_slot_alone_excludes_shared_until_dropped() {
    run_serial(|| {
        let slot = process_slot(true);
        let (started, starting) = mpsc::channel();
        let (acquired, received) = mpsc::channel();
        thread::spawn(move || {
            started.send(()).unwrap();
            let _slot = process_slot(false);
            acquired.send(()).unwrap();
        });
        starting.recv_timeout(HANG_GUARD).unwrap();
        // Under load this pause can only produce a false pass, never a false failure.
        thread::sleep(Duration::from_millis(200));
        assert_eq!(received.try_recv(), Err(mpsc::TryRecvError::Empty));
        drop(slot);
        received.recv_timeout(HANG_GUARD).unwrap();
    });
}
