//! `index <dir>` runs init, then polls status until ready. The fake's call log and logical clock establish
//! the calls and readiness deadline; the init-bound test uses a short real delay.
use serde_json::json;

use super::{
    botlink_json, fake_calls, mcp_result, run_adapter, side_dir, side_env, side_path, AdapterRun,
};
use crate::test_dir::TestDir;

const STATUS: &str = "**CodeGraph Status**\n\nFiles: 3";

fn building(repo: &str) -> String {
    mcp_result(
        &format!("CodeGraph is building the index for {repo}. It is not ready yet; retry shortly."),
        false,
    )
}

fn index(dir: &TestDir, timeout_s: &str) -> AdapterRun {
    let mut env = side_env(&dir.path);
    env.push(("PARITY_READY_POLL_S".to_string(), "0.1".to_string()));
    env.push(("PARITY_READY_TIMEOUT_S".to_string(), timeout_s.to_string()));
    run_adapter(&dir.path, &["index", &side_path(&dir.path, "repo")], &env)
}

fn assert_status_calls(dir: &TestDir) -> usize {
    let repo = side_path(&dir.path, "repo");
    let calls = fake_calls(&dir.path);
    assert!(!calls.is_empty(), "init was not called");
    assert_eq!(calls[0].args, ["init", "-y", "."]);
    assert_eq!(calls[0].cwd, repo);
    assert_eq!(calls[0].home, side_path(&dir.path, "home"));
    assert_eq!(calls[0].state, side_path(&dir.path, "state"));
    for call in &calls[1..] {
        assert_eq!(call.cwd, repo, "status runs in <dir>");
        assert_eq!(botlink_json(call, "status"), json!({"projectPath": repo}));
    }
    calls.len() - 1
}

#[test]
fn index_polls_until_status_is_ready() {
    let dir = side_dir("index-ready");
    let repo = side_path(&dir.path, "repo");
    dir.write("fake/reply.1", "init complete\n");
    dir.write("fake/reply.2", &building(&repo));
    dir.write("fake/reply.3", &building(&repo));
    dir.write("fake/reply", &mcp_result(STATUS, false));
    let run = index(&dir, "30");
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(run.stdout, "init complete\n", "index prints init output, not status");
    assert_eq!(assert_status_calls(&dir), 3, "two building answers, then ready");
}

// The ready bound has passed when the verb gives up: only what the code decides then is asserted, never how many
// polls a 1 s real clock allowed (S-34, S-50).
#[test]
fn index_gives_up_after_the_ready_timeout() {
    let dir = side_dir("index-never");
    let repo = side_path(&dir.path, "repo");
    dir.write("fake/reply.1", "init complete\n");
    dir.write("fake/reply", &building(&repo));
    let run = index(&dir, "1");
    assert_eq!(run.code, 1, "{run:?}");
    assert_eq!(run.stdout, "init complete\n");
    assert!(run.stderr.contains("tessera: index not ready after 1 s"), "{run:?}");
    assert!(
        run.stderr.contains(&format!("last answer: CodeGraph is building the index for {repo}.")),
        "stderr carries the last answer's first line: {run:?}"
    );
    assert!(assert_status_calls(&dir) >= 1, "it asked at least once");
}

/// `index` on the logical clock (S-50, plan Revision 3's seam): `fake/clock` starts at 0 and is handed over as
/// PARITY_READY_CLOCK_FILE, the ready bound is 3 s and the poll `poll_s`. Init leaves the clock at zero;
/// the fake's later calls set it to `clock.<n>` or n, and a logical wait advances it.
fn index_on_clock(dir: &TestDir, poll_s: &str) -> AdapterRun {
    dir.write("fake/clock", "0");
    dir.write("fake/clock.1", "0");
    let mut env = side_env(&dir.path);
    env.push(("PARITY_READY_POLL_S".to_string(), poll_s.to_string()));
    env.push(("PARITY_READY_TIMEOUT_S".to_string(), "3".to_string()));
    env.push(("PARITY_READY_CLOCK_FILE".to_string(), side_path(&dir.path, "fake/clock")));
    run_adapter(&dir.path, &["index", &side_path(&dir.path, "repo")], &env)
}

fn building_dir(label: &str) -> TestDir {
    let dir = side_dir(label);
    dir.write("fake/reply.1", "init complete\n");
    dir.write("fake/reply", &building(&side_path(&dir.path, "repo")));
    dir
}

fn assert_not_ready(dir: &TestDir, run: &AdapterRun) {
    let repo = side_path(&dir.path, "repo");
    assert_eq!(run.code, 1, "{run:?}");
    assert_eq!(run.stdout, "init complete\n");
    assert!(run.stderr.contains("tessera: index not ready after 3 s"), "{run:?}");
    assert!(
        run.stderr.contains(&format!("last answer: CodeGraph is building the index for {repo}.")),
        "{run:?}"
    );
}

// Deadline 3; status calls 2, 3 and 4 set the clock to 1, 2 and 3 respectively.
#[test]
fn index_polls_until_the_logical_deadline() {
    let dir = building_dir("index-clock");
    dir.write("fake/clock.2", "1");
    dir.write("fake/clock.3", "2");
    dir.write("fake/clock.4", "3");
    let run = index_on_clock(&dir, "0.01");
    assert_not_ready(&dir, &run);
    assert_eq!(assert_status_calls(&dir), 3, "calls fixed by the logical clock");
}

// The first status call leaves the clock at 2; the wait reaches the deadline before another call starts.
#[test]
fn index_starts_no_call_after_the_deadline_passes_in_the_wait() {
    let dir = building_dir("index-clock-a");
    dir.write("fake/clock.2", "2");
    let run = index_on_clock(&dir, "2");
    assert_not_ready(&dir, &run);
    assert_eq!(assert_status_calls(&dir), 1, "no call after the deadline");
}

// A ready answer waiting on the second status call must never be asked after the deadline.
#[test]
fn index_accepts_no_ready_answer_from_a_call_after_the_deadline() {
    let dir = building_dir("index-clock-b");
    dir.write("fake/clock.2", "2");
    dir.write("fake/reply.3", &mcp_result(STATUS, false));
    let run = index_on_clock(&dir, "2");
    assert_not_ready(&dir, &run);
    assert_eq!(assert_status_calls(&dir), 1, "no call after the deadline");
}

// A status call started before the deadline and finished after it; its ready answer is accepted.
#[test]
fn index_accepts_a_ready_answer_from_a_call_started_before_the_deadline() {
    let dir = side_dir("index-clock-c");
    dir.write("fake/clock.2", "5");
    dir.write("fake/reply.1", "init complete\n");
    dir.write("fake/reply", &mcp_result(STATUS, false));
    let run = index_on_clock(&dir, "2");
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(run.stdout, "init complete\n");
    assert_eq!(assert_status_calls(&dir), 1);
}

// The first status call leaves the clock at 2.5, so the 10 s poll is cut to the 0.5 s left: the logical wait ends at 3
// and no second call starts. No timing is asserted; run_adapter's 60 s guard only stops a hang.
#[test]
fn index_bounds_the_wait_by_the_budget_left() {
    let dir = building_dir("index-clock-d");
    dir.write("fake/clock.2", "2.5");
    let run = index_on_clock(&dir, "10");
    assert_not_ready(&dir, &run);
    assert_eq!(assert_status_calls(&dir), 1, "no call after the deadline");
    let clock: f64 = dir.read("fake/clock").trim().parse().expect("the clock file holds seconds");
    assert_eq!(clock, 3.0, "the wait advanced the logical clock to the deadline, no further");
}

// The first status call answers only after the ready bound has passed. It runs under its own call guard
// (PARITY_CALL_TIMEOUT_S), not the time left on the ready bound, so its answer is the one reported.
#[test]
fn index_lets_a_slow_status_call_answer_past_the_ready_bound() {
    let dir = side_dir("index-slow");
    let repo = side_path(&dir.path, "repo");
    dir.write("fake/reply.1", "init complete\n");
    dir.write("fake/reply", &building(&repo));
    dir.write("fake/delay.2", "2");
    let run = index(&dir, "1");
    assert_eq!(run.code, 1, "{run:?}");
    assert!(
        run.stderr.contains(&format!("last answer: CodeGraph is building the index for {repo}.")),
        "the slow first call was not cut at the ready bound: {run:?}"
    );
    assert!(assert_status_calls(&dir) >= 1, "it asked at least once");
}

#[test]
fn index_stops_at_once_on_a_usage_error() {
    let dir = side_dir("index-usage");
    dir.write("fake/reply.1", "init complete\n");
    dir.write("fake/code.2", "64");
    dir.write("fake/reply", &mcp_result(STATUS, false));
    let run = index(&dir, "2");
    assert_eq!(run.code, 1, "{run:?}");
    assert_eq!(assert_status_calls(&dir), 1, "no poll after botlink exit 64");
}

#[test]
fn index_propagates_init_failure_without_polling() {
    let dir = side_dir("index-init-fail");
    dir.write("fake/reply.1", "init failed\n");
    dir.write("fake/code.1", "17");
    let run = index(&dir, "2");
    assert_eq!(run.code, 17, "{run:?}");
    assert_eq!(run.stdout, "init failed\n");
    assert_eq!(run.stderr, "");
    assert_eq!(assert_status_calls(&dir), 0);
}

#[test]
fn index_init_uses_ready_timeout_not_call_timeout() {
    let dir = side_dir("index-init-bound");
    dir.write("fake/reply.1", "init complete\n");
    dir.write("fake/delay.1", "3");
    dir.write("fake/reply", &mcp_result(STATUS, false));
    let mut env = side_env(&dir.path);
    env.push(("PARITY_CALL_TIMEOUT_S".into(), "2".into()));
    env.push(("PARITY_READY_TIMEOUT_S".into(), "60".into()));
    let run = run_adapter(&dir.path, &["index", &side_path(&dir.path, "repo")], &env);
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(run.stdout, "init complete\n");
    assert!(assert_status_calls(&dir) >= 1);
}
