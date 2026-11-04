//! The natural-exit/group-observation hang guard matches the 20 s stop budget, not one production `ps` child's 2 s cap.
//! The collection cases use a real, short-lived, creation-owned child with piped output, and scripted probes and
//! clocks for the unknown and late answers, without elapsed-time assertions. The collector still polls real children
//! with sleeps and a physical deadline, and each case releases its own fixture.
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use crate::cleanup::{
    clean_command, guard_audit, guard_env, guard_force_stop, guard_observation_script,
    guard_probe_restore, guard_registry, guard_spawn, GuardEvent, GuardObservationClock,
    GuardObservationProbe, GuardObservationStep, GuardProbeFact, GuardProbeProof,
};
use crate::test_dir::TestDir;

use super::{guard_output_with, natural_collection_allowance};

/// The probe count with the first and last eight answers, so a long kernel loop cannot flood a failure message.
fn bounded(probes: &[GuardProbeFact]) -> String {
    format!(
        "{} probes; first 8 {:?}; last 8 {:?}",
        probes.len(),
        &probes[..probes.len().min(8)],
        &probes[probes.len().saturating_sub(8)..]
    )
}

#[test]
fn natural_collection_allowance_is_the_twenty_second_stop_budget() {
    assert_eq!(natural_collection_allowance(), Duration::from_secs(20));
}

/// A short child that writes `out` to stdout and `err` to stderr (three bytes each), then exits with 3 by itself.
fn lookup(root: &Path) -> u32 {
    let mut command = clean_command("/bin/sh", &guard_env());
    command
        .args(["-c", "printf out; printf err >&2; exit 3"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    guard_spawn(root, &mut command).expect("the lookup starts with creation ownership")
}

fn step(
    probe: GuardObservationProbe,
    before: GuardObservationClock,
    after: GuardObservationClock,
) -> GuardObservationStep {
    GuardObservationStep {
        probe,
        before,
        after,
    }
}

fn ms(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

/// The pending creation handles, the completed proofs and the events the registry holds for this root.
fn fixture_state(path: &Path) -> (usize, Vec<GuardProbeProof>, Vec<GuardEvent>) {
    let fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
    let fixture = fixtures
        .get(path)
        .expect("the retained fixture is registered");
    (
        fixture.processes.len(),
        fixture.completed.clone(),
        fixture.events.clone(),
    )
}

#[test]
fn guard_output_injected_unknown_then_real_esrch_before_deadline_collects_and_defers_delete() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-output-recover");
    let path = root.path.clone();
    let pid = lookup(&path);
    let audit = guard_audit(&path);
    let mut script = guard_observation_script(
        &path,
        vec![
            step(
                GuardObservationProbe::InjectedError(Some(libc::EPERM)),
                GuardObservationClock::BeforeDeadline(ms(200)),
                GuardObservationClock::BeforeDeadline(ms(150)),
            ),
            step(
                GuardObservationProbe::RealKernelUntilAbsent,
                GuardObservationClock::BeforeDeadline(ms(150)),
                GuardObservationClock::BeforeDeadline(ms(100)),
            ),
        ],
    );
    let output = guard_output_with(&path, pid, Some(&mut script))
        .unwrap_or_else(|why| panic!("the lookup was not collected: {why}"));
    let (pending, completed, events) = fixture_state(&path);
    let kept = path.exists();
    assert_eq!(
        script.probes.first().map(|p| p.source),
        Some("fixture injection"),
        "{}",
        bounded(&script.probes)
    );
    assert_eq!(
        script
            .probes
            .iter()
            .filter(|p| p.absent == Ok(true))
            .count(),
        1,
        "the first kernel absence must end the collection: {}",
        bounded(&script.probes)
    );
    assert_eq!(output.stdout, b"out");
    assert_eq!(output.stderr, b"err");
    assert_eq!(output.status.code(), Some(3), "{:?}", output.status);
    assert_eq!(pending, 0, "the exited child is still pending: {events:?}");
    assert_eq!(completed.len(), 1, "{completed:?}");
    let proof = &completed[0];
    assert_eq!(proof.pid, pid);
    assert_eq!(proof.status, output.status);
    assert_eq!(proof.group.source, "libc::kill(-pgid, 0)");
    assert_eq!(proof.group.returned, Some(-1));
    assert_eq!(proof.group.errno, Some(libc::ESRCH));
    assert_eq!(proof.group.absent, Ok(true));
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, GuardEvent::Signal(_) | GuardEvent::Deleted(_))),
        "collection signalled or deleted the root: {events:?}"
    );
    assert!(
        kept,
        "collection deleted the root before its owner dropped it"
    );

    let collected = events.len();
    drop(root);
    let audited = audit.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(
        audited.starts_with(&events),
        "the audit lost collection events: {audited:?}"
    );
    let later = audited.get(collected..).unwrap_or_default();
    assert!(!path.exists(), "the owner Drop did not delete the root");
    assert!(
        later.iter().any(|e| matches!(e, GuardEvent::Deleted(_))),
        "the owner Drop did not record the deletion: {later:?}"
    );
    assert!(
        later
            .iter()
            .all(|e| matches!(e, GuardEvent::PreDelete(..) | GuardEvent::Deleted(_))),
        "the owner Drop re-probed or signalled the child: {later:?}"
    );
    assert!(
        later.iter().any(|e| matches!(
            e,
            GuardEvent::PreDelete(_, proofs) if proofs.iter().any(|p| p.pid == pid)
        )),
        "the owner Drop did not delete with the retained proof: {later:?}"
    );
}

#[test]
fn guard_output_persistent_unknown_at_the_deadline_retains_root_and_pending_child() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-output-unknown");
    let path = root.path.clone();
    let pid = lookup(&path);
    let mut script = guard_observation_script(
        &path,
        vec![
            step(
                GuardObservationProbe::InjectedError(Some(libc::EPERM)),
                GuardObservationClock::BeforeDeadline(ms(500)),
                GuardObservationClock::BeforeDeadline(ms(400)),
            ),
            step(
                GuardObservationProbe::InjectedError(Some(libc::EPERM)),
                GuardObservationClock::BeforeDeadline(ms(100)),
                GuardObservationClock::AtDeadline,
            ),
        ],
    );
    let output = guard_output_with(&path, pid, Some(&mut script));
    let (pending, completed, events) = fixture_state(&path);
    let kept = path.exists();
    guard_probe_restore(&path);
    guard_force_stop(&path);
    let why = output.expect_err("an unknown absence at the deadline was collected as output");
    assert!(
        why.contains("UNKNOWN")
            && why.contains("deadline")
            && why.contains("EPERM")
            && why.contains(&pid.to_string()),
        "the expired unknown was not reported with its pid, deadline and last errno: {why}"
    );
    assert!(kept, "an unproved collection released the root: {events:?}");
    assert_eq!(
        (pending, completed.len()),
        (1, 0),
        "the pending child was not kept, or a completed proof appeared: {events:?}"
    );
    assert!(
        !events.iter().any(|e| matches!(
            e,
            GuardEvent::Signal(_) | GuardEvent::Deleted(_) | GuardEvent::ExitProved(_)
        )),
        "an unproved collection signalled, deleted or proved exit: {events:?}"
    );
    assert!(
        !script.exhausted,
        "the scripted deadline did not end it: {:?}",
        script.probes
    );
    assert!(
        script
            .probes
            .iter()
            .all(|p| p.source == "fixture injection" && p.errno == Some(libc::EPERM)),
        "{:?}",
        script.probes
    );
}

#[test]
fn guard_output_kernel_esrch_at_or_after_the_logical_deadline_never_publishes_output() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    for after in [
        GuardObservationClock::AtDeadline,
        GuardObservationClock::AfterDeadline(ms(10)),
    ] {
        let root = TestDir::new("guard-output-late");
        let path = root.path.clone();
        let pid = lookup(&path);
        let mut script = guard_observation_script(
            &path,
            vec![step(
                GuardObservationProbe::RealKernelUntilAbsent,
                GuardObservationClock::BeforeDeadline(ms(100)),
                after,
            )],
        );
        let output = guard_output_with(&path, pid, Some(&mut script));
        let (pending, completed, events) = fixture_state(&path);
        let kept = path.exists();
        guard_force_stop(&path);
        assert!(
            output.is_err(),
            "{after:?} ESRCH published output: {output:?}"
        );
        assert!(
            script.probes.last().is_some_and(|p| p.absent == Ok(true)),
            "{after:?}: no genuine kernel absence inside the physical bound: {}",
            bounded(&script.probes)
        );
        assert!(kept, "{after:?} ESRCH released the root: {events:?}");
        assert_eq!(
            (pending, completed.len()),
            (1, 0),
            "{after:?} ESRCH moved the pending child to a completed proof: {events:?}"
        );
        assert!(
            !events.iter().any(|e| matches!(
                e,
                GuardEvent::GroupExited(_) | GuardEvent::ExitProved(_) | GuardEvent::Deleted(_)
            )),
            "{after:?} ESRCH proved exit or deleted: {events:?}"
        );
        assert!(!script.exhausted, "{}", bounded(&script.probes));
    }
}
