use std::sync::{mpsc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

use super::await_condition::await_condition;

const HANG_GUARD: Duration = Duration::from_secs(600);

#[test]
fn returns_true_when_condition_becomes_true_while_waiting() {
    let state = Mutex::new(false);
    let changed = Condvar::new();
    thread::scope(|scope| {
        let guard = state.lock().unwrap();
        scope.spawn(|| {
            let mut value = state.lock().unwrap();
            *value = true;
            drop(value);
            changed.notify_all();
        });
        assert!(await_condition(&changed, guard, |value| *value, HANG_GUARD));
    });
}

#[test]
fn returns_true_for_an_already_satisfied_condition_with_zero_limit() {
    let state = Mutex::new(true);
    let changed = Condvar::new();
    assert!(await_condition(&changed, state.lock().unwrap(), |value| *value, Duration::ZERO));
}

#[test]
fn returns_false_for_an_unsatisfied_condition_with_zero_limit() {
    let state = Mutex::new(false);
    let changed = Condvar::new();
    assert!(!await_condition(&changed, state.lock().unwrap(), |value| *value, Duration::ZERO));
}

#[test]
fn keeps_waiting_after_notification_that_does_not_satisfy_condition() {
    let state = Mutex::new(0_u32);
    let changed = Condvar::new();
    let (observed, observation) = mpsc::channel();
    thread::scope(|scope| {
        let state = &state;
        let changed = &changed;
        let guard = state.lock().unwrap();
        scope.spawn(move || {
            let mut value = state.lock().unwrap();
            *value += 1;
            drop(value);
            changed.notify_all();
            if observation.recv().is_ok() {
                let mut value = state.lock().unwrap();
                *value += 1;
                drop(value);
                changed.notify_all();
            }
        });
        assert!(await_condition(changed, guard, move |value| {
            if *value == 1 {
                let _ = observed.send(());
            }
            *value >= 2
        }, HANG_GUARD));
    });
    assert_eq!(*state.lock().unwrap(), 2);
}
