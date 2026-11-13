use super::builder_test_support::idle_shared;
use super::cold_build_knob_wait::cold_build_knob_wait;

fn never_parks() {
    panic!("parked, so the knob was taken as a wait");
}

#[test]
fn the_job_reads_exactly_the_forks_knob_name() {
    let (shared, _) = idle_shared("cold-build-knob-name");
    let mut asked = Vec::new();
    let waited = cold_build_knob_wait(
        &shared,
        |name| {
            asked.push(name.to_owned());
            None
        },
        never_parks,
    );
    // The fork's knob name (4fdda779 cold-build.ts:145-157), written out so a renamed constant fails here.
    assert_eq!(asked, ["CODEGRAPH_BUILDER_COLD_BUILD_DELAY_MS"]);
    assert_eq!(waited, None);
}

#[test]
fn a_set_knob_reaches_the_wait() {
    let (shared, _) = idle_shared("cold-build-knob-set");
    shared.lock().stopping = true;
    // An hour-long knob reaches the wait; the preset stop ends it before it parks, and the wait reports the stop.
    let waited = cold_build_knob_wait(&shared, |_| Some("3600000".to_owned()), never_parks);
    assert_eq!(waited, Some(true));
}

#[test]
fn an_unset_or_invalid_knob_never_waits() {
    let (shared, _) = idle_shared("cold-build-knob-unset");
    assert_eq!(cold_build_knob_wait(&shared, |_| None, never_parks), None);
    assert_eq!(cold_build_knob_wait(&shared, |_| Some("abc".to_owned()), never_parks), None);
}

mod integration {
    use std::time::{Duration, Instant};

    use super::*;

    #[test]
    fn a_set_knob_waits_its_milliseconds() {
        let (shared, _) = idle_shared("cold-build-knob-waits");
        let started = Instant::now();
        let waited = cold_build_knob_wait(&shared, |_| Some("20".into()), || {});
        // A knob of "20" waits 20 ms and nothing stops it, so the delay runs out; a lower bound only, so load cannot
        // fail it, and a wait shorter than the knob's value does.
        assert_eq!(waited, Some(false));
        assert!(started.elapsed() >= Duration::from_millis(20), "{:?}", started.elapsed());
    }
}
