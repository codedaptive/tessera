use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, mpsc::TryRecvError, Arc};
use std::time::{Duration, Instant};

use super::bounded_measurement::bounded_measurement;
use super::measurement_registry::MeasurementRegistry;
use super::measurement_test_support::LIMIT;

#[test]
fn a_zero_budget_without_a_pending_root_never_admits_work() {
    static REGISTRY: MeasurementRegistry = MeasurementRegistry::new();
    let samples = AtomicUsize::new(0);
    let clock = || {
        samples.fetch_add(1, Ordering::SeqCst);
        Instant::now()
    };
    let answer = bounded_measurement(
        &REGISTRY,
        Path::new("before-work"),
        Path::new("pinned.db"),
        Duration::ZERO,
        &clock,
        |_, _| panic!("zero budget must not invoke work"),
    );
    assert_eq!(answer.unwrap(), None);
    assert_eq!(samples.load(Ordering::SeqCst), 1);
    assert!(REGISTRY.is_idle());
}

#[test]
fn a_rejected_admission_drops_the_phase_sender_without_starting_work() {
    static REGISTRY: MeasurementRegistry = MeasurementRegistry::new();
    let (phase, phase_signal) = mpsc::channel::<()>();
    let runs = Arc::new(AtomicUsize::new(0));
    let work_runs = runs.clone();
    let (answer, answered) = mpsc::channel();
    // The lock is held by this test, so admission must reject without blocking. The caller runs on its own thread
    // and the answer is awaited inside the lock: a blocking admission times out here instead of hanging.
    let (caller, received) = REGISTRY.with_admission_locked(|| {
        let caller = std::thread::spawn(move || {
            let result = bounded_measurement(
                &REGISTRY,
                Path::new("measure/a"),
                Path::new("pinned.db"),
                Duration::from_secs(1),
                &Instant::now,
                move |_, _| {
                    work_runs.fetch_add(1, Ordering::SeqCst);
                    let _ = phase.send(());
                    Ok(None)
                },
            );
            let _ = answer.send(result);
        });
        (caller, answered.recv_timeout(LIMIT))
    });
    let result = received.expect("admission must not wait for the registry lock");
    caller.join().unwrap();
    assert_eq!(result.unwrap(), None, "a contended registry answers unknown");
    assert_eq!(
        runs.load(Ordering::SeqCst),
        0,
        "the rejected work and its phase hook never run"
    );
    assert_eq!(
        phase_signal.try_recv(),
        Err(TryRecvError::Disconnected),
        "the rejected closure's phase sender is dropped, so the held phase receiver disconnects"
    );
    assert!(
        REGISTRY.is_idle(),
        "no pending root or live thread remains once the lock is released"
    );
}
