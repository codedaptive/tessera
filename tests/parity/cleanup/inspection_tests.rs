//! `tool/fork.sh stop` when `ps` times out. Each `ps` child has a 2 s cap. A timed-out identity lookup is retried once,
//! fresh, within the shared 20 s stop budget. These initial identity-proof failures signal neither target; the adapter
//! deletes no resources. A stand-in `ps` reserves each invocation and its hold before Node or real ps startup. Its
//! bounded trace separates wrapper entry, a held lookup's Node entry and real ps span, or a free lookup's direct ps exec.
//! A panic captures it before sandbox removal. Held and free lookups are read from that trace, never from elapsed time.
use std::time::{Duration, Instant};

use crate::test_dir::TestDir;

use super::fork_stop_tests::{adapter, fork_setup, start, started};
use super::{
    install_ps_shim, is_alive, ps_shim_running, read_shim_trace, run_sh, set_var,
    shim_reservations, spawn_detached, spawn_detached_reaped, trace_wrappers, wait_until, Reaper,
    ShimEvidence,
};

#[path = "snapshot_diag_stall.rs"]
mod snapshot_diag_stall;
#[path = "snapshot_diagnostics_tests.rs"]
mod snapshot_diagnostics_tests;

use snapshot_diag_stall::StalledStop;
#[cfg(target_os = "macos")]
#[path = "snapshot_revalidation_tests.rs"]
mod snapshot_revalidation_tests;

/// The whole stop budget of tool/stop_budget.mjs. A hang guard only: each ps child has its own 2 s cap.
const STOP_BUDGET: Duration = Duration::from_secs(20);

// slow: teardown may wait up to the 60 s fixture hang guard on a starved host.
#[test]
fn cleanup_inspection_retries_a_transient_ps_timeout_and_stops_the_owned_server_and_builder() {
    let root = TestDir::new("cleanup-inspection-transient");
    let _evidence = ShimEvidence {
        root: root.path.clone(),
    };
    let (fork, state, env) = fork_setup(&root.path);
    let server = start(&root.path, &fork, &state, "server", "respond", &env);
    let builder = start(&root.path, &fork, &state, "builder", "respond", &env);
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    assert!(
        started(&state, "server") && started(&state, "builder"),
        "the fake fork did not start"
    );
    let shim_env = install_ps_shim(&root.path, "transient", &env);
    let stop = run_sh(&adapter(), &["fork", "stop"], &shim_env);
    assert_eq!(
        stop.code, 0,
        "the stop failed after an initially timed-out ps lookup: {}",
        stop.stderr
    );
    assert!(
        !is_alive(server),
        "the run-owned server (pid {server}) still runs after a retried stop"
    );
    assert!(
        !is_alive(builder),
        "the run-owned builder (pid {builder}) still runs after a retried stop"
    );
    assert!(
        wait_until(3, || !ps_shim_running(&root.path)),
        "a held ps-shim Node process outlived the stop"
    );
    let trace = read_shim_trace(&root.path);
    assert!(
        trace.lines().any(|line| line == "wrapper 1 hold"),
        "the timed-out lookup was not the held one; trace:\n{trace}"
    );
    assert!(
        trace.lines().any(|line| line == "wrapper 2 free"),
        "the retry was not a free lookup; trace:\n{trace}"
    );
}

// slow: every lookup is held to the 2 s cap, so a stop that retries once spends two caps (about 4 s) before it fails.
// slow: teardown may wait up to the 60 s fixture hang guard on a starved host.
#[test]
fn cleanup_inspection_fails_and_signals_nothing_when_ps_keeps_timing_out() {
    let root = TestDir::new("cleanup-inspection-persistent");
    let _evidence = ShimEvidence {
        root: root.path.clone(),
    };
    let (fork, state, env) = fork_setup(&root.path);
    let server = start(&root.path, &fork, &state, "server", "respond", &env);
    let builder = start(&root.path, &fork, &state, "builder", "respond", &env);
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    assert!(
        started(&state, "server") && started(&state, "builder"),
        "the fake fork did not start"
    );
    let shim_env = install_ps_shim(&root.path, "persistent", &env);
    let began = Instant::now();
    let stop = run_sh(&adapter(), &["fork", "stop"], &shim_env);
    let took = began.elapsed();
    assert_ne!(
        stop.code, 0,
        "a stop that never proved the server or builder identity reported success"
    );
    assert!(
        took < STOP_BUDGET,
        "the stop ran past its {STOP_BUDGET:?} budget: {took:?}"
    );
    assert!(
        is_alive(server),
        "the unproven server (pid {server}) was signalled"
    );
    assert!(
        is_alive(builder),
        "the unproven builder (pid {builder}) was signalled"
    );
    assert!(
        wait_until(3, || !ps_shim_running(&root.path)),
        "a held ps-shim Node process outlived the stop"
    );
    let trace = read_shim_trace(&root.path);
    assert!(
        trace.lines().any(|line| line == "wrapper 1 hold")
            && trace.lines().any(|line| line == "wrapper 2 hold"),
        "the timed-out lookups were not both held; trace:\n{trace}"
    );
    assert_eq!(
        trace_wrappers(&trace),
        vec![1, 2],
        "the stop's lookups were not exactly the initial lookup and one retry; trace:\n{trace}"
    );
    assert_eq!(
        shim_reservations(&root.path),
        vec![1, 2],
        "the stop reserved other than exactly two lookup folders; trace:\n{trace}"
    );
}

// slow: teardown may wait up to the 60 s fixture hang guard on a starved host.
#[test]
fn cleanup_inspection_signals_nothing_when_the_identity_changes_between_attempts() {
    let root = TestDir::new("cleanup-inspection-swap");
    let _evidence = ShimEvidence {
        root: root.path.clone(),
    };
    let (fork, state, env) = fork_setup(&root.path);
    let server = start(&root.path, &fork, &state, "server", "respond", &env);
    let unrelated = spawn_detached(&root.path, &["sleep", "300"], &env);
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    assert!(started(&state, "server"), "the fake server did not start");
    let mut shim_env = install_ps_shim(&root.path, "swap", &env);
    set_var(&mut shim_env, "PS_SHIM_SWAP_FROM", &server.to_string());
    set_var(&mut shim_env, "PS_SHIM_SWAP_TO", &unrelated.to_string());
    let stop = run_sh(&adapter(), &["fork", "stop"], &shim_env);
    assert_ne!(
        stop.code, 0,
        "a server whose identity changed between attempts was reported stopped"
    );
    assert!(
        is_alive(server),
        "the stale identity proof signalled the owned server (pid {server})"
    );
    assert!(
        is_alive(unrelated),
        "the process now at the changed identity (pid {unrelated}) was signalled"
    );
    assert!(
        wait_until(3, || !ps_shim_running(&root.path)),
        "a held ps-shim Node process outlived the stop"
    );
}

/// Longer than the whole 20 s stop budget on its own, so only a stop that reads the injected test clock survives it.
const STALL: Duration = Duration::from_secs(21);

// slow: real ~21 s SIGSTOP stall, the point of the test.
// slow: teardown may wait up to the 60 s fixture hang guard on a starved host.
#[test]
fn cleanup_inspection_stop_with_a_stall_tolerant_test_clock_survives_a_sigstop_longer_than_the_budget() {
    let root = TestDir::new("cleanup-inspection-stall-clock");
    let _evidence = ShimEvidence {
        root: root.path.clone(),
    };
    let (fork, state, env) = fork_setup(&root.path);
    let bin = fork.join("dist/bin/codegraph.js").display().to_string();
    let state_arg = state.display().to_string();
    let start_reaped = |role: &str| {
        spawn_detached_reaped(
            &root.path,
            &["node", bin.as_str(), "hold", role, state_arg.as_str(), "respond"],
            &env,
        )
    };
    let server = start_reaped("server");
    let builder = start_reaped("builder");
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    assert!(
        started(&state, "server") && started(&state, "builder"),
        "the fake fork did not start"
    );
    // Any mode the wrapper does not name holds nothing: every lookup execs /bin/ps directly.
    let shim_env = install_ps_shim(&root.path, "free", &env);
    let clock = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/parity/cleanup/fixtures/stall_tolerant_clock.mjs")
        .display()
        .to_string();
    let mut stop = StalledStop::spawn(
        &adapter(),
        &["fork", "stop", "--test-clock", clock.as_str()],
        &shim_env,
    );
    let end = Instant::now() + Duration::from_secs(10);
    while !read_shim_trace(&root.path)
        .lines()
        .any(|line| line.starts_with("ps-start "))
    {
        assert!(
            Instant::now() < end,
            "the stop started no free ps lookup; trace:\n{}",
            read_shim_trace(&root.path)
        );
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(
        stop.stall(STALL),
        "the stop's Node process was not seen stopped, so the stall never happened"
    );
    let stop = stop.finish(STOP_BUDGET + Duration::from_secs(10));
    assert!(
        !stop.stderr.contains("kind=deadline"),
        "the {STALL:?} stall exhausted the stop budget on the real clock (--test-clock unused): {}",
        stop.stderr
    );
    assert_eq!(
        stop.code, 0,
        "the stop failed after a stall the test clock tolerates: {}",
        stop.stderr
    );
    assert!(
        !is_alive(server),
        "the run-owned server (pid {server}) still runs after the stalled stop"
    );
    assert!(
        !is_alive(builder),
        "the run-owned builder (pid {builder}) still runs after the stalled stop"
    );
}
