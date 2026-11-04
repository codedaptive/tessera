use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant};

use super::bounded_measurement::bounded_measurement;
use super::measurement_registry::MeasurementRegistry;
use super::PendingChangeCounts;
use crate::store::StoreError;

// Distinct roots: a call on a root already in flight joins that measurement instead of taking a slot.
fn root(name: &str) -> &Path {
    Path::new(name)
}

#[test]
fn the_deadline_returns_unknown_while_discovery_is_still_blocked() {
    static ACTIVE: MeasurementRegistry = MeasurementRegistry::new();
    let (release, blocked) = mpsc::channel();
    let (began, started) = mpsc::channel();
    let before = Instant::now();
    let result = bounded_measurement(
        &ACTIVE,
        root("measure/a"),
        Path::new("index.db"),
        Duration::from_millis(20),
        &Instant::now,
        move |_, _| {
            began.send(()).unwrap();
            // Models discovery or a store read that cannot cooperatively check the deadline.
            let _ = blocked.recv();
            Ok(Some(PendingChangeCounts {
                added: 9,
                ..Default::default()
            }))
        },
    );
    let elapsed = before.elapsed();
    // Release before asserting, so even a failing assertion cannot strand the worker.
    let _ = release.send(());
    ACTIVE.end();
    assert_eq!(
        result.unwrap(),
        None,
        "a late count is unknown, not a partial answer"
    );
    assert!(
        elapsed < Duration::from_secs(1),
        "the caller must not join blocked discovery"
    );
    assert!(
        started.try_recv().is_ok(),
        "the blocked discovery actually started"
    );
}

#[test]
fn timed_out_workers_keep_the_two_slots_until_they_exit() {
    static ACTIVE: MeasurementRegistry = MeasurementRegistry::new();
    let mut releases = Vec::new();
    for name in ["measure/a", "measure/b"] {
        let (release, blocked) = mpsc::channel();
        releases.push(release);
        assert_eq!(
            bounded_measurement(
                &ACTIVE,
                root(name),
                Path::new("index.db"),
                Duration::from_millis(20),
                &Instant::now,
                move |_, _| {
                    let _ = blocked.recv();
                    Ok(Some(PendingChangeCounts::default()))
                }
            )
            .unwrap(),
            None
        );
    }
    let held = ACTIVE.unfinished();
    let third = bounded_measurement(
        &ACTIVE,
        root("measure/c"),
        Path::new("index.db"),
        Duration::from_secs(1),
        &Instant::now,
        |_, _| {
            panic!("a third measurement must not be started");
        },
    );
    for release in releases {
        let _ = release.send(());
    }
    ACTIVE.end();
    assert_eq!(held, 2);
    assert_eq!(third.unwrap(), None);
    assert_eq!(
        bounded_measurement(
            &ACTIVE,
            root("measure/c"),
            Path::new("index.db"),
            Duration::from_secs(1),
            &Instant::now,
            |_, _| { Ok(Some(PendingChangeCounts::default())) }
        )
        .unwrap(),
        Some(PendingChangeCounts::default()),
        "exited workers release their slots"
    );
    ACTIVE.end();
}

#[test]
fn progress_checks_the_injected_clock_and_unknown_drops_the_receiver() {
    static ACTIVE: MeasurementRegistry = MeasurementRegistry::new();
    let start = Instant::now();
    let ticks = AtomicUsize::new(0);
    let clock = || start + Duration::from_secs(ticks.fetch_add(1, Ordering::SeqCst) as u64);
    let (ended, finished) = mpsc::channel();
    let result = bounded_measurement(
        &ACTIVE,
        root("measure/a"),
        Path::new("index.db"),
        Duration::from_secs(3),
        &clock,
        move |progress, _| {
            let mut checkpoints = 0;
            while progress.send(Ok(None)).is_ok() {
                checkpoints += 1;
            }
            ended.send(checkpoints).unwrap();
            Ok(None)
        },
    );
    let checkpoints = finished.recv_timeout(Duration::from_secs(1)).unwrap();
    ACTIVE.end();
    assert_eq!(result.unwrap(), None);
    assert!(
        checkpoints > 0,
        "the deadline was reached during the count, not at entry"
    );
}

#[test]
fn the_slot_is_held_until_the_final_answer_is_received() {
    static ACTIVE: MeasurementRegistry = MeasurementRegistry::new();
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
            bounded_measurement(
                &ACTIVE,
                root("measure/a"),
                Path::new("index.db"),
                Duration::from_secs(60),
                &clock,
                move |_, _| {
                    let _ = ready.send(());
                    Ok(Some(PendingChangeCounts {
                        added: 1,
                        ..Default::default()
                    }))
                },
            )
        });
        let ready_signalled = ready_seen.recv_timeout(Duration::from_secs(5)).is_ok();
        // Wait for the slot to be released, or for the deadline, so a held slot is observed rather than assumed.
        let deadline = Instant::now() + Duration::from_secs(1);
        while ACTIVE.unfinished() != 0 && Instant::now() < deadline {
            std::thread::yield_now();
        }
        let held = ACTIVE.unfinished();
        let _ = bounded_measurement(
            &ACTIVE,
            root("measure/b"),
            Path::new("index.db"),
            Duration::from_millis(50),
            &Instant::now,
            move |_, _| {
                let _ = second_held.recv();
                Ok(None)
            },
        );
        let _ = bounded_measurement(
            &ACTIVE,
            root("measure/c"),
            Path::new("index.db"),
            Duration::from_millis(50),
            &Instant::now,
            move |_, _| {
                let _ = third_started.send(());
                let _ = third_held.recv();
                Ok(None)
            },
        );
        let third_admitted = third_seen.recv_timeout(Duration::from_secs(1)).is_ok();
        // Release every blocked party before any assertion, so a failing assertion cannot strand a worker.
        drop(hold);
        let _ = second_release.send(());
        let _ = third_release.send(());
        (held, third_admitted, ready_signalled)
    });
    assert!(
        ready_signalled,
        "the work callback must return its final answer"
    );
    assert_eq!(
        held, 1,
        "the slot is held until the final answer is received, not when the work returns"
    );
    assert!(
        !third_admitted,
        "a third measurement must not start while two workers are live"
    );
    ACTIVE.end();
}

#[test]
fn a_contended_registry_answers_unknown_without_waiting_for_its_lock() {
    static ACTIVE: MeasurementRegistry = MeasurementRegistry::new();
    let (answer, answered) = mpsc::channel();
    let mut caller = None;
    let result = ACTIVE.with_admission_locked(|| {
        caller = Some(std::thread::spawn(move || {
            answer
                .send(bounded_measurement(
                    &ACTIVE,
                    root("measure/a"),
                    Path::new("index.db"),
                    Duration::from_secs(60),
                    &Instant::now,
                    |_, _| {
                        panic!("registry contention must not start a worker");
                    },
                ))
                .unwrap();
        }));
        // Read before the lock is released, so blocking admission would fail rather than strand the test.
        answered.recv_timeout(Duration::from_secs(1))
    });
    caller.unwrap().join().unwrap();
    assert_eq!(
        result
            .expect("admission must not wait for the registry lock")
            .unwrap(),
        None
    );
    assert!(ACTIVE.is_idle());
}

#[test]
fn a_poisoned_registry_answers_unknown_without_starting_a_worker() {
    static ACTIVE: MeasurementRegistry = MeasurementRegistry::new();
    assert!(std::thread::spawn(
        || ACTIVE.with_admission_locked(|| -> () { panic!("poison this test's registry") })
    )
    .join()
    .is_err());
    assert!(ACTIVE.is_poisoned());
    assert_eq!(
        bounded_measurement(
            &ACTIVE,
            root("measure/a"),
            Path::new("index.db"),
            Duration::from_secs(1),
            &Instant::now,
            |_, _| {
                panic!("a poisoned registry must not start a worker");
            }
        )
        .unwrap(),
        None
    );
}

#[test]
fn store_errors_are_returned_and_worker_unknown_is_not_an_empty_count() {
    static ACTIVE: MeasurementRegistry = MeasurementRegistry::new();
    let result = bounded_measurement(
        &ACTIVE,
        root("measure/a"),
        Path::new("index.db"),
        Duration::from_secs(1),
        &Instant::now,
        |_, _| Err(StoreError::ReadOnly),
    );
    assert!(matches!(result, Err(StoreError::ReadOnly)));
    assert_eq!(
        bounded_measurement(
            &ACTIVE,
            root("measure/a"),
            Path::new("index.db"),
            Duration::from_secs(1),
            &Instant::now,
            |_, _| Ok(None)
        )
        .unwrap(),
        None
    );
    ACTIVE.end();
}
