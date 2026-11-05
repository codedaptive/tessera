//! Unit 1 behaviour 7: `stop` reads server.pid / builder.pid in PARITY_STATE (Tessera's JSON lock records), runs
//! `daemon --stop` and polls the pids under one bound, PARITY_STOP_TIMEOUT_S. The live processes are detached
//! sleeps (not this test's children), killed by `Leftovers` whatever the outcome.
use super::{
    alive, detached_sleep, fake_calls, run_adapter, side_dir, side_env, side_path, AdapterRun,
    Leftovers,
};
use crate::test_dir::TestDir;

fn server_pid(dir: &TestDir, pid: u32) {
    let state = side_path(&dir.path, "state");
    dir.write(
        "state/server.pid",
        &format!(
            r#"{{"pid":{pid},"version":"0.1.0","socketPath":"{state}/server.sock","startedAt":"2026-11-04T00:00:00Z","stateDir":"{state}","stateId":"s1"}}"#
        ),
    );
}

/// `stop` under an injected bound of `bound_s` seconds.
fn stop_within(dir: &TestDir, bound_s: &str) -> AdapterRun {
    let mut env = side_env(&dir.path);
    env.push(("PARITY_STOP_TIMEOUT_S".to_string(), bound_s.to_string()));
    run_adapter(&dir.path, &["stop"], &env)
}

/// `stop` under a 1 s bound, for the tests that prove the bound itself.
fn stop(dir: &TestDir) -> AdapterRun {
    stop_within(dir, "1")
}

fn assert_one_daemon_stop(dir: &TestDir) {
    let calls = fake_calls(&dir.path);
    assert_eq!(calls.len(), 1, "one daemon --stop: {calls:?}");
    assert_eq!(calls[0].args, ["daemon", "--stop"]);
    assert_eq!(calls[0].home, side_path(&dir.path, "home"));
    assert_eq!(calls[0].state, side_path(&dir.path, "state"));
}

#[test]
fn stop_without_pid_files_exits_0_without_a_call() {
    let dir = side_dir("stop-none");
    let run = stop(&dir);
    assert_eq!(run.code, 0, "{run:?}");
    assert!(fake_calls(&dir.path).is_empty(), "nothing to stop, nothing run");
}

#[test]
fn stop_succeeds_when_daemon_stop_ends_server_and_builder() {
    let dir = side_dir("stop-ends");
    let (server, builder) = (detached_sleep(), detached_sleep());
    let _left = Leftovers { root: dir.path.clone(), pids: vec![server, builder] };
    server_pid(&dir, server);
    dir.write(
        "state/builder.pid",
        &format!(r#"{{"pid":{builder},"serverPid":{server},"startTime":1762214400000}}"#),
    );
    dir.write("fake/stop.sh", &format!("kill {server} {builder}\n"));
    // The production budget, as a hang guard only: success is proved by the evidence below, not by the clock.
    let run = stop_within(&dir, "20");
    assert_eq!(run.code, 0, "{run:?}");
    assert_one_daemon_stop(&dir);
    assert!(!alive(server) && !alive(builder), "both gone");
}

#[test]
fn stop_names_a_survivor_after_the_bound() {
    let dir = side_dir("stop-survivor");
    let server = detached_sleep();
    let _left = Leftovers { root: dir.path.clone(), pids: vec![server] };
    server_pid(&dir, server);
    let run = stop(&dir);
    assert_eq!(run.code, 1, "{run:?}");
    assert!(run.stderr.contains(&server.to_string()), "stderr names {server}: {run:?}");
    assert_one_daemon_stop(&dir);
    assert!(alive(server), "the adapter sends no signal of its own");
}

#[test]
fn stop_fails_closed_on_a_malformed_server_pid() {
    let dir = side_dir("stop-malformed");
    dir.write("state/server.pid", "not json");
    let run = stop(&dir);
    assert_eq!(run.code, 1, "{run:?}");
}

#[test]
fn stop_fails_closed_on_a_builder_pid_without_a_numeric_pid() {
    let dir = side_dir("stop-nopid");
    dir.write("state/builder.pid", r#"{"pid":"abc","serverPid":1,"startTime":1}"#);
    let run = stop(&dir);
    assert_eq!(run.code, 1, "{run:?}");
}

#[test]
fn stop_ends_a_hung_daemon_stop_at_the_bound() {
    let dir = side_dir("stop-hang");
    let server = detached_sleep();
    let _left = Leftovers { root: dir.path.clone(), pids: vec![server] };
    server_pid(&dir, server);
    dir.write("fake/stop.sh", "echo $$ > \"$d/stop_pid\"\nexec sleep 300\n");
    let run = stop(&dir);
    assert_eq!(run.code, 1, "{run:?}");
    assert_one_daemon_stop(&dir);
    let hung: u32 = dir.read("fake/stop_pid").trim().parse().unwrap();
    let gone = (0..100).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(50));
        !alive(hung)
    });
    assert!(gone, "the hung daemon --stop ({hung}) was killed at the bound");
}
