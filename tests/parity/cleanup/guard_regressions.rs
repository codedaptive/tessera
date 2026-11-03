//! Real setup failures and controlled backend failures exercise the same owning boundary as Reaper and TestDir.
//! Evidence is captured before each regression releases only its own retained resources through creation handles.
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};

use crate::test_dir::TestDir;

use super::{
    clean_command, guard_audit, guard_env, guard_force_stop, guard_registry, guard_replay,
    guard_spawn, is_alive, spawn_detached, wait_until, GuardEvent, GuardSignal, Reaper,
};

fn guard_setup_then_fail(root: &Path, pid: &mut u32) -> Result<(), String> {
    *pid = spawn_detached(root, &["sleep", "300"], &guard_env());
    Err("the builder never answered".to_string())
}

fn assert_order(events: &[GuardEvent], pid: u32) {
    let exited = events
        .iter()
        .position(|e| *e == GuardEvent::ExitProved(pid));
    let deleted = events
        .iter()
        .position(|e| matches!(e, GuardEvent::Deleted(_)));
    assert!(
        exited.is_some_and(|at| deleted.is_some_and(|gone| at < gone)),
        "the folder was deleted before child {pid}'s exit was proved: {events:?}"
    );
}

#[test]
fn guard_first_child_is_stopped_before_its_folder_when_setup_panics() {
    let mut made = PathBuf::new();
    let mut pids = Vec::new();
    let mut audit = None;
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let root = TestDir::new("guard-unwind");
        made = root.path.clone();
        audit = Some(guard_audit(&root.path));
        pids.push(spawn_detached(&root.path, &["sleep", "300"], &guard_env()));
        pids.push(spawn_detached(&root.path, &["sleep", "300"], &guard_env()));
        // No Reaper has been constructed: both results must already belong to the sandbox.
        panic!("setup failed after its children started");
    }));
    let alive = pids.iter().any(|pid| is_alive(*pid));
    let removed = !made.exists();
    let events = audit.unwrap().lock().unwrap().clone();
    guard_force_stop(&made);
    assert!(outcome.is_err(), "the setup did not panic");
    assert!(
        !alive,
        "a child outlived the unwind that removed its folder"
    );
    assert!(removed, "{} survived the unwind", made.display());
    for pid in pids {
        assert_order(&events, pid);
    }
}

#[test]
fn guard_first_child_is_stopped_before_its_folder_when_setup_returns_an_error() {
    let root = TestDir::new("guard-error");
    let path = root.path.clone();
    let audit = guard_audit(&path);
    let mut pid = 0;
    let result = guard_setup_then_fail(&path, &mut pid);
    drop(root);
    let alive = is_alive(pid);
    let removed = !path.exists();
    let events = audit.lock().unwrap().clone();
    guard_force_stop(&path);
    assert!(result.is_err(), "the setup did not fail");
    assert!(
        !alive,
        "child {pid} outlived the failed setup that removed its folder"
    );
    assert!(removed, "{} survived the failed setup", path.display());
    assert_order(&events, pid);
}

#[test]
fn guard_a_failed_second_spawn_keeps_the_first_result_owned() {
    let root = TestDir::new("guard-second-spawn");
    let path = root.path.clone();
    let pid = spawn_detached(&path, &["sleep", "300"], &guard_env());
    let failed = guard_spawn(
        &path,
        &mut clean_command("/no-such-parity-process", &guard_env()),
    );
    drop(root);
    let alive = is_alive(pid);
    let removed = !path.exists();
    guard_force_stop(&path);
    assert!(failed.is_err(), "the deliberately missing program started");
    assert!(
        !alive,
        "the failed second spawn lost ownership of the first child"
    );
    assert!(removed, "{} survived observed cleanup", path.display());
}

#[test]
fn guard_teardown_observes_each_exit_before_it_deletes_the_folder() {
    let root = TestDir::new("guard-ordering");
    let first = spawn_detached(&root.path, &["sleep", "300"], &guard_env());
    let second = spawn_detached(&root.path, &["sleep", "300"], &guard_env());
    let report = guard_replay(&root.path, GuardSignal::Kill, &[]);
    let alive = is_alive(first) || is_alive(second);
    let removed = !root.path.exists();
    guard_force_stop(&root.path);
    assert!(report.diagnostic.is_none(), "{report:?}");
    assert!(
        !alive && removed,
        "the observed boundary did not finish teardown"
    );
    assert_order(&report.events, first);
    assert_order(&report.events, second);
}

#[test]
fn guard_an_unproved_stop_during_an_unwind_keeps_the_folder() {
    let root = TestDir::new("guard-unproved");
    let path = root.path.clone();
    let audit = guard_audit(&path);
    let pid = spawn_detached(&path, &["sleep", "300"], &guard_env());
    guard_registry()
        .lock()
        .unwrap()
        .get_mut(&path)
        .unwrap()
        .signal = GuardSignal::ClaimSuccess;
    let outcome = catch_unwind(AssertUnwindSafe(move || {
        let root = root;
        let _teardown = Reaper {
            root: root.path.clone(),
        };
        panic!("the original test failure");
    }));
    let kept = path.exists();
    let alive = is_alive(pid);
    let events = audit.lock().unwrap().clone();
    guard_force_stop(&path);
    assert_eq!(
        outcome.unwrap_err().downcast_ref::<&str>(),
        Some(&"the original test failure")
    );
    assert!(
        kept && alive,
        "an unproved stop lost its live child or folder: {events:?}"
    );
    assert!(
        events.iter().any(|event| match event {
            GuardEvent::Retained(root, why) =>
                root == &path
                    && why.contains(&path.display().to_string())
                    && why.contains(&pid.to_string())
                    && why.contains("exit is unproved"),
            _ => false,
        }),
        "missing path/identity/failure diagnostic during unwind: {events:?}"
    );
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, GuardEvent::Deleted(_) | GuardEvent::ExitProved(_))),
        "{events:?}"
    );
    assert!(
        !is_alive(pid) && !path.exists(),
        "retained fixture was not eventually released"
    );
}

#[test]
fn guard_a_live_pid_that_is_not_the_owned_process_is_never_signalled() {
    let root = TestDir::new("guard-identity");
    let outside = TestDir::new("guard-identity-foreign");
    let owned = spawn_detached(&root.path, &["sleep", "300"], &guard_env());
    let unrelated = spawn_detached(&outside.path, &["sleep", "300"], &guard_env());
    // The claimed record names another creation, even though the numeric target is live.
    guard_registry()
        .lock()
        .unwrap()
        .get_mut(&root.path)
        .unwrap()
        .processes[0]
        .expected = unrelated;
    let report = guard_replay(&root.path, GuardSignal::Kill, &[]);
    let kept = root.path.exists();
    let alive = is_alive(unrelated) && is_alive(owned);
    guard_force_stop(&root.path);
    drop(outside);
    assert!(
        !report
            .events
            .iter()
            .any(|e| matches!(e, GuardEvent::Signal(_))),
        "{report:?}"
    );
    assert!(
        kept && alive,
        "identity mismatch was not fail-closed: {report:?}"
    );
    let why = report
        .diagnostic
        .expect("identity mismatch must surface a diagnostic");
    assert!(
        why.contains("creation identity mismatch")
            && why.contains(&root.path.display().to_string()),
        "{why}"
    );
}

#[test]
fn guard_a_tool_named_only_by_a_pid_file_is_never_signalled() {
    let root = TestDir::new("guard-pid-file");
    let outside = TestDir::new("guard-pid-file-foreign");
    let tool = spawn_detached(&outside.path, &["sleep", "300"], &guard_env());
    root.write("tool.pid", &format!("{tool}\n"));
    let named: u32 = root.read("tool.pid").trim().parse().unwrap();
    let report = guard_replay(&root.path, GuardSignal::Kill, &[named]);
    let kept = root.path.exists();
    let alive = is_alive(tool);
    guard_force_stop(&root.path);
    drop(outside);
    assert!(
        !report
            .events
            .iter()
            .any(|e| matches!(e, GuardEvent::Signal(_))),
        "{report:?}"
    );
    assert!(
        kept && alive,
        "a pid file alone granted teardown authority: {report:?}"
    );
    let why = report
        .diagnostic
        .expect("unowned PID must surface a diagnostic");
    assert!(
        why.contains("no creation ownership") && why.contains(&root.path.display().to_string()),
        "{why}"
    );
}

fn guard_descendant_exit_before_delete(unwind: bool) {
    let root = TestDir::new("guard-descendant");
    let path = root.path.clone();
    let audit = guard_audit(&path);
    let marker = path.join("grandchild.pid");
    let leader = spawn_detached(
        &path,
        &[
            "sh",
            "-c",
            "sleep 300 & printf '%s\\n' \"$!\" > \"$1\"; wait",
            "fixture",
            marker.to_str().unwrap(),
        ],
        &guard_env(),
    );
    let ready = wait_until(3, || {
        std::fs::read_to_string(&marker)
            .ok()
            .is_some_and(|text| text.trim().parse::<u32>().is_ok())
    });
    let grandchild = std::fs::read_to_string(&marker)
        .ok()
        .and_then(|text| text.trim().parse::<u32>().ok());
    let outcome = catch_unwind(AssertUnwindSafe(move || {
        let root = root;
        let _reaper = Reaper {
            root: root.path.clone(),
        };
        if unwind {
            panic!("descendant fixture unwinds");
        }
    }));
    let gone = grandchild.is_some_and(|pid| !is_alive(pid));
    let removed = !path.exists();
    let events = audit.lock().unwrap().clone();
    guard_force_stop(&path);
    assert!(ready, "the grandchild did not start");
    assert_eq!(outcome.is_err(), unwind);
    assert!(
        gone && removed && !is_alive(leader),
        "descendant teardown was incomplete: {events:?}"
    );
    let group = events
        .iter()
        .position(|e| *e == GuardEvent::GroupExited(leader));
    let deleted = events
        .iter()
        .position(|e| matches!(e, GuardEvent::Deleted(_)));
    assert!(
        group.is_some_and(|at| deleted.is_some_and(|gone| at < gone)),
        "{events:?}"
    );
    assert_order(&events, leader);
}

#[test]
fn guard_real_descendant_exit_is_observed_before_normal_sandbox_deletion() {
    guard_descendant_exit_before_delete(false);
}

#[test]
fn guard_real_descendant_exit_is_observed_before_unwind_sandbox_deletion() {
    guard_descendant_exit_before_delete(true);
}

#[test]
fn guard_a_claimed_success_retains_live_resources_and_returns_a_path_diagnostic() {
    let root = TestDir::new("guard-unproved-return");
    let path = root.path.clone();
    let pid = spawn_detached(&path, &["sleep", "300"], &guard_env());
    let report = guard_replay(&path, GuardSignal::ClaimSuccess, &[]);
    let kept = path.exists();
    let alive = is_alive(pid);
    guard_force_stop(&path);
    assert!(
        kept && alive,
        "a claimed success released live resources: {report:?}"
    );
    let why = report
        .diagnostic
        .expect("failed observation must report retention");
    assert!(
        why.contains(&path.display().to_string())
            && why.contains(&pid.to_string())
            && why.contains("exit is unproved"),
        "{why}"
    );
    assert!(
        !report
            .events
            .iter()
            .any(|e| matches!(e, GuardEvent::ExitProved(_) | GuardEvent::Deleted(_))),
        "{:?}",
        report.events
    );
    assert!(
        !is_alive(pid) && !path.exists(),
        "retained fixture was not eventually released"
    );
}
