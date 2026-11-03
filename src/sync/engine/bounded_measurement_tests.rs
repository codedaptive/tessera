use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::Mutex;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use super::bounded_measurement::bounded_measurement;
use super::PendingChangeCounts;
use crate::store::StoreError;

fn unfinished(workers: &Mutex<Vec<JoinHandle<()>>>) -> usize {
    workers.lock().unwrap().iter().filter(|worker| !worker.is_finished()).count()
}

fn idle(workers: &Mutex<Vec<JoinHandle<()>>>) {
    let deadline = Instant::now() + Duration::from_secs(1);
    loop {
        let mut workers = workers.lock().unwrap();
        if workers.iter().all(JoinHandle::is_finished) {
            for worker in workers.drain(..) {
                worker.join().unwrap();
            }
            return;
        }
        drop(workers);
        assert!(Instant::now() < deadline, "the released measurement worker must exit");
        std::thread::yield_now();
    }
}

#[test]
fn the_deadline_returns_unknown_while_discovery_is_still_blocked() {
    static ACTIVE: Mutex<Vec<JoinHandle<()>>> = Mutex::new(Vec::new());
    let (release, blocked) = mpsc::channel();
    let (began, started) = mpsc::channel();
    let before = Instant::now();
    let result = bounded_measurement(&ACTIVE, Duration::from_millis(20), &Instant::now, move |_| {
        began.send(()).unwrap();
        // Models discovery or a store read that cannot cooperatively check the deadline.
        let _ = blocked.recv();
        Ok(Some(PendingChangeCounts { added: 9, ..Default::default() }))
    });
    let elapsed = before.elapsed();
    // Release before asserting, so even a failing assertion cannot strand the worker.
    let _ = release.send(());
    idle(&ACTIVE);
    assert_eq!(result.unwrap(), None, "a late count is unknown, not a partial answer");
    assert!(elapsed < Duration::from_secs(1), "the caller must not join blocked discovery");
    assert!(started.try_recv().is_ok(), "the blocked discovery actually started");
}

#[test]
fn timed_out_workers_keep_the_two_slots_until_they_exit() {
    static ACTIVE: Mutex<Vec<JoinHandle<()>>> = Mutex::new(Vec::new());
    let mut releases = Vec::new();
    for _ in 0..2 {
        let (release, blocked) = mpsc::channel();
        releases.push(release);
        assert_eq!(
            bounded_measurement(&ACTIVE, Duration::from_millis(20), &Instant::now, move |_| {
                let _ = blocked.recv();
                Ok(Some(PendingChangeCounts::default()))
            }).unwrap(),
            None
        );
    }
    let held = unfinished(&ACTIVE);
    let third = bounded_measurement(&ACTIVE, Duration::from_secs(1), &Instant::now, |_| {
        panic!("a third measurement must not be started");
    });
    for release in releases {
        let _ = release.send(());
    }
    idle(&ACTIVE);
    assert_eq!(held, 2);
    assert_eq!(third.unwrap(), None);
    assert_eq!(
        bounded_measurement(&ACTIVE, Duration::from_secs(1), &Instant::now, |_| {
            Ok(Some(PendingChangeCounts::default()))
        }).unwrap(),
        Some(PendingChangeCounts::default()),
        "exited workers release their slots"
    );
    idle(&ACTIVE);
}

#[test]
fn progress_checks_the_injected_clock_and_unknown_drops_the_receiver() {
    static ACTIVE: Mutex<Vec<JoinHandle<()>>> = Mutex::new(Vec::new());
    let start = Instant::now();
    let ticks = AtomicUsize::new(0);
    let clock = || start + Duration::from_secs(ticks.fetch_add(1, Ordering::SeqCst) as u64);
    let (ended, finished) = mpsc::channel();
    let result = bounded_measurement(&ACTIVE, Duration::from_secs(3), &clock, move |progress| {
        let mut checkpoints = 0;
        while progress.send(Ok(None)).is_ok() {
            checkpoints += 1;
        }
        ended.send(checkpoints).unwrap();
        Ok(None)
    });
    let checkpoints = finished.recv_timeout(Duration::from_secs(1)).unwrap();
    idle(&ACTIVE);
    assert_eq!(result.unwrap(), None);
    assert!(checkpoints > 0, "the deadline was reached during the count, not at entry");
}

#[test]
fn the_slot_is_held_until_the_final_answer_is_received() {
    static ACTIVE: Mutex<Vec<JoinHandle<()>>> = Mutex::new(Vec::new());
    let gate = Mutex::new(());
    let hold = gate.lock().unwrap();
    let start = Instant::now();
    let calls = AtomicUsize::new(0);
    // Call 0 is the entry and call 1 the first receive: holding the gate there keeps the caller from receiving, so
    // the worker's final send cannot complete while its work has already returned.
    let clock = || {
        if calls.fetch_add(1, Ordering::SeqCst) == 1 {
            drop(gate.lock().unwrap());
        }
        start
    };
    let (ready, ready_seen) = mpsc::channel();
    let (second_release, second_held) = mpsc::channel::<()>();
    let (third_started, third_seen) = mpsc::channel();
    let (third_release, third_held) = mpsc::channel::<()>();
    let (held, third_admitted, ready_signalled) = std::thread::scope(|scope| {
        scope.spawn(move || {
            bounded_measurement(&ACTIVE, Duration::from_secs(60), &clock, move |_| {
                let _ = ready.send(());
                Ok(Some(PendingChangeCounts { added: 1, ..Default::default() }))
            })
        });
        let ready_signalled = ready_seen.recv_timeout(Duration::from_secs(5)).is_ok();
        // Wait for the slot to be released, or for the deadline, so a held slot is observed rather than assumed.
        let deadline = Instant::now() + Duration::from_secs(1);
        while unfinished(&ACTIVE) != 0 && Instant::now() < deadline {
            std::thread::yield_now();
        }
        let held = unfinished(&ACTIVE);
        let _ = bounded_measurement(&ACTIVE, Duration::from_millis(50), &Instant::now, move |_| {
            let _ = second_held.recv();
            Ok(None)
        });
        let _ = bounded_measurement(&ACTIVE, Duration::from_millis(50), &Instant::now, move |_| {
            let _ = third_started.send(());
            let _ = third_held.recv();
            Ok(None)
        });
        let third_admitted = third_seen.recv_timeout(Duration::from_secs(1)).is_ok();
        // Release every blocked party before any assertion, so a failing assertion cannot strand a worker.
        drop(hold);
        let _ = second_release.send(());
        let _ = third_release.send(());
        (held, third_admitted, ready_signalled)
    });
    assert!(ready_signalled, "the work callback must return its final answer");
    assert_eq!(held, 1, "the slot is held until the final answer is received, not when the work returns");
    assert!(!third_admitted, "a third measurement must not start while two workers are live");
    idle(&ACTIVE);
}

#[test]
fn a_contended_registry_answers_unknown_without_waiting_for_its_lock() {
    static ACTIVE: Mutex<Vec<JoinHandle<()>>> = Mutex::new(Vec::new());
    let hold = ACTIVE.lock().unwrap();
    let (answer, answered) = mpsc::channel();
    let result = std::thread::scope(|scope| {
        scope.spawn(move || {
            answer.send(bounded_measurement(&ACTIVE, Duration::from_secs(60), &Instant::now, |_| {
                panic!("registry contention must not start a worker");
            })).unwrap();
        });
        let result = answered.recv_timeout(Duration::from_secs(1));
        // Release before the scoped join, so blocking admission would fail rather than strand the test.
        drop(hold);
        result
    });
    assert_eq!(result.expect("admission must not wait for the registry lock").unwrap(), None);
    assert!(ACTIVE.lock().unwrap().is_empty());
}

#[test]
fn a_poisoned_registry_answers_unknown_without_starting_a_worker() {
    static ACTIVE: Mutex<Vec<JoinHandle<()>>> = Mutex::new(Vec::new());
    assert!(std::thread::spawn(|| {
        let _hold = ACTIVE.lock().unwrap();
        panic!("poison this test's registry");
    }).join().is_err());
    assert!(ACTIVE.is_poisoned());
    assert_eq!(
        bounded_measurement(&ACTIVE, Duration::from_secs(1), &Instant::now, |_| {
            panic!("a poisoned registry must not start a worker");
        }).unwrap(),
        None
    );
}

#[test]
fn store_errors_are_returned_and_worker_unknown_is_not_an_empty_count() {
    static ACTIVE: Mutex<Vec<JoinHandle<()>>> = Mutex::new(Vec::new());
    let result = bounded_measurement(&ACTIVE, Duration::from_secs(1), &Instant::now, |_| Err(StoreError::ReadOnly));
    assert!(matches!(result, Err(StoreError::ReadOnly)));
    assert_eq!(bounded_measurement(&ACTIVE, Duration::from_secs(1), &Instant::now, |_| Ok(None)).unwrap(), None);
    idle(&ACTIVE);
}
