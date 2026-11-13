//! The scenario verbs through tool/tool.sh: `jobs` and `open-dbs` answer from the state dir, a fresh `call` and an
//! `index` under PARITY_COLD_BUILD_DELAY_MS are skipped, and PARITY_IDLE_MS reaches Tessera as
//! CODEGRAPH_PROJECT_IDLE_TIMEOUT_MS. Where no call is due, the fake's log must stay empty.
use std::path::Path;
use std::process::Command;

use serde_json::json;

use super::{fake_calls, last_line, run_adapter, side_dir, side_env, side_path, AdapterRun, Leftovers};

/// A detached sleep holding `files` open: the parent `sh` opens them before the fork, so the sleep has them from
/// its first instant, and the parent exits, so the sleep is never this test's zombie. `Leftovers` kills it.
fn detached_holder(files: &[String]) -> u32 {
    let opens: Vec<String> = files.iter().enumerate().map(|(i, f)| format!("{}<'{f}'", i + 3)).collect();
    let script = format!("exec {}; sleep 120 >/dev/null 2>&1 </dev/null & echo $!", opens.join(" "));
    let out = Command::new("sh").args(["-c", &script]).output().expect("sh starts a sleep");
    String::from_utf8_lossy(&out.stdout).trim().parse().expect("sh printed the sleep's pid")
}

/// The side env with lsof reachable (macOS keeps it in /usr/sbin) and `extra` appended.
fn env_with(root: &Path, extra: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut env = side_env(root);
    let path = format!("{}:/usr/sbin:/usr/bin:/bin", std::env::var("PATH").unwrap_or_default());
    env.push(("PATH".to_string(), path));
    env.extend(extra.iter().map(|(k, v)| (k.to_string(), v.to_string())));
    env
}

fn assert_skipped_without_a_call(root: &Path, run: &AdapterRun, reason: &str) {
    assert_eq!((run.code, run.stdout.as_str()), (4, ""), "{run:?}");
    assert_eq!(last_line(&run.stderr), format!("tessera: skipped: not served: {reason}"));
    assert!(fake_calls(root).is_empty(), "Tessera was called");
}

#[test]
fn jobs_and_open_dbs_answer_from_the_state_dir() {
    let dir = side_dir("scenario-state");
    dir.write(
        "state/builder.log",
        "2026-11-12T10:00:00.000Z job start cold-build /r/x\n\
         2026-11-12T10:00:01.000Z job end cold-build /r/x ok\n\
         2026-11-12T10:00:03.000Z builder up\n\
         2026-11-12T10:00:04.000Z job end seed /r/wt failed: disk full\n",
    );
    let held: Vec<String> = ["tessera.db", "other.db", "tessera.db-wal"]
        .iter()
        .map(|name| {
            dir.write(&format!("repo/.codegraph/{name}"), "");
            side_path(&dir.path, &format!("repo/.codegraph/{name}"))
        })
        .collect();
    let server = detached_holder(&held);
    let _left = Leftovers { root: dir.path.clone(), pids: vec![server] };
    dir.write("state/server.pid", &format!(r#"{{"pid": {server}}}"#));
    let env = env_with(&dir.path, &[]);

    let jobs = run_adapter(&dir.path, &["jobs"], &env);
    let expected_jobs = "start cold-build /r/x\nend cold-build /r/x ok\nend seed /r/wt failed: disk full\n";
    assert_eq!((jobs.code, jobs.stdout.as_str()), (0, expected_jobs), "{jobs:?}");

    let dbs = run_adapter(&dir.path, &["open-dbs"], &env);
    assert_eq!((dbs.code, dbs.stdout.as_str()), (0, format!("{}\n", held[0]).as_str()), "{dbs:?}");
    assert!(fake_calls(&dir.path).is_empty(), "Tessera was called");
}

#[test]
fn idle_ms_reaches_tessera_only_when_set() {
    for (label, extra, expected) in [
        ("scenario-idle-set", vec![("PARITY_IDLE_MS", "2000")], "2000"),
        ("scenario-idle-unset", vec![], "<unset>"),
    ] {
        let dir = side_dir(label);
        let repo = side_path(&dir.path, "repo");
        let run = run_adapter(&dir.path, &["cli", &repo, "status"], &env_with(&dir.path, &extra));
        assert_eq!(run.code, 0, "{label}: {run:?}");
        let calls = fake_calls(&dir.path);
        assert_eq!(calls.len(), 1, "{label}: {calls:?}");
        assert_eq!(calls[0].idle, expected, "{label}");
    }
}

#[test]
fn a_fresh_call_is_skipped_and_a_non_fresh_one_is_sent() {
    let dir = side_dir("scenario-fresh");
    let repo = side_path(&dir.path, "repo");
    let fresh = json!({"projectPath": repo, "fresh": true}).to_string();
    let run = run_adapter(&dir.path, &["call", &repo, "codegraph_status", &fresh], &env_with(&dir.path, &[]));
    assert_skipped_without_a_call(&dir.path, &run, "fresh");

    let stale = json!({"projectPath": repo, "fresh": false}).to_string();
    run_adapter(&dir.path, &["call", &repo, "codegraph_status", &stale], &env_with(&dir.path, &[]));
    let calls = fake_calls(&dir.path);
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].args, ["botlink", "call", "codegraph_status", stale.as_str()]);
}

#[test]
fn an_index_under_a_cold_build_delay_is_skipped() {
    let dir = side_dir("scenario-delay");
    let repo = side_path(&dir.path, "repo");
    let env = env_with(&dir.path, &[("PARITY_COLD_BUILD_DELAY_MS", "6000")]);
    let run = run_adapter(&dir.path, &["index", &repo], &env);
    assert_skipped_without_a_call(&dir.path, &run, "PARITY_COLD_BUILD_DELAY_MS (no cold-build hold)");
}
