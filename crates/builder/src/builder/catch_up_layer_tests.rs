use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use super::builder_test_support::idle_shared;
use super::catch_up_layer::catch_up_layer;
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use super::root_key::root_key;
use super::service_shared::ServiceShared;
use super::CatchUpOutcome;
use crate::JobKind;
use ::watch_sync::WatchSyncError;
use super::builder_test_support::default_key;

/// A service with no runner and `/r` held by this process, with the key it is held under.
fn held(name: &str) -> (Arc<ServiceShared>, String) {
    let (shared, _) = idle_shared(name);
    let key = root_key(Path::new("/r"));
    shared.lock().holds.insert(default_key(&key), Hold { phase: HoldPhase::Held, owner: true, ..Hold::opening(1) });
    (shared, key)
}

/// The number of `CatchUp` jobs of `key` waiting in the queue.
fn waiting_catch_ups(shared: &ServiceShared, key: &str) -> usize {
    shared.lock().queue.state().waiting.iter().filter(|job| job.kind == JobKind::CatchUp && job.root == key).count()
}

#[test]
fn a_root_not_held_is_not_held() {
    let (shared, _) = idle_shared("catch-up-layer-not-held");
    assert_eq!(
        catch_up_layer(&shared, "/nowhere", Duration::ZERO, None),
        Err(WatchSyncError::NotHeld("/nowhere is not held by the index builder".into()))
    );
}

#[test]
fn a_catch_up_still_waiting_at_the_bound_times_out_and_a_second_call_joins_it() {
    let (shared, key) = held("catch-up-layer-timed-out");
    assert_eq!(catch_up_layer(&shared, "/r", Duration::ZERO, None), Ok(CatchUpOutcome::TimedOut));
    assert_eq!(waiting_catch_ups(&shared, &key), 1, "the catch-up keeps waiting");
    assert_eq!(catch_up_layer(&shared, "/r", Duration::ZERO, None), Ok(CatchUpOutcome::TimedOut));
    assert_eq!(waiting_catch_ups(&shared, &key), 1, "the second call joined the waiting catch-up");
}
