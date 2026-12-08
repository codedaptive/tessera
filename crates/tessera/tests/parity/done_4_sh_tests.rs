//! bin/done-4.sh, the Done 4 drive, on macOS: four interleaved cold indexes (fork, tessera, tessera, fork), each
//! written as one run record (done/cold_index/read_run_records.rs has the schema), with the caller's other
//! CODEGRAPH_* and TESSERA_* variables kept out of the indexing command, then
//! the Rust step as its own ccjin check; an argument or an existing run root is refused (exit 2) before anything runs.
//! The fork is a fake codegraph.js that prints both summary lines and records its environment;
//! Tessera is a copy of the stripped /usr/bin/true, which prints nothing.
//! The drive runs only on macOS, so the whole file is macOS only; a `uname` shim stands in for another system.
#![cfg(target_os = "macos")]
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::cleanup::{base_env, build_sandbox, run_sh_in, set_var, FORK_COMMIT};
use crate::done::cold_index::{read_run_records, ColdIndexRuns, Side};
use crate::test_dir::TestDir;

/// The fake fork: writes HOME and its CODEGRAPH_* and TESSERA_* variables to `$FAKE_DIR/fork-env-<pid>`, then
/// prints the two summary lines, or with FAKE_FORK_SIGNAL set dies of SIGKILL first. With FAKE_FORK_CHILD set it
/// first starts a detached `sleep 30` holding its stdout and stderr, which outlives it, and names its pid in
/// `$FAKE_DIR/child-<pid>`.
const FAKE_FORK: &str = r#"const fs = require('fs');
const names = Object.keys(process.env).filter((k) => /^(CODEGRAPH|TESSERA)_/.test(k)).sort();
const lines = [`HOME=${process.env.HOME}`, ...names.map((k) => `${k}=${process.env[k]}`)];
fs.writeFileSync(`${process.env.FAKE_DIR}/fork-env-${process.pid}`, lines.join('\n') + '\n');
if (process.env.FAKE_FORK_SIGNAL) process.kill(process.pid, 'SIGKILL');
if (process.env.FAKE_FORK_CHILD) {
  const c = require('child_process').spawn('sleep', ['30'], {detached: true, stdio: 'inherit'});
  fs.writeFileSync(`${process.env.FAKE_DIR}/child-${c.pid}`, '');
  c.unref();
}
console.log('◆  Indexed 3 files');
console.log('●  1,234 nodes, 56 edges in 1s');
"#;

/// The detached child's lifetime in the fake fork, in milliseconds: a fork run's wall must stay below it.
const CHILD_MS: u64 = 30_000;

/// What a row's drive leaves behind.
enum Then {
    /// Stopped before the Rust step: no ccjin.log, no evidence folder.
    Stopped,
    /// Off macOS: the one not-run record and the Rust step, no run folders.
    NotRun,
    /// The four runs and the Rust step; the exit recorded for the fork runs.
    Ran(i32),
}

struct Row {
    name: &'static str,
    args: &'static [&'static str],
    /// Variables set for the drive.
    vars: &'static [&'static str],
    /// Variables removed from the drive's environment.
    unset: &'static [&'static str],
    /// An executable sh script put first on PATH: its name and body.
    shim: Option<(&'static str, &'static str)>,
    root_exists: bool,
    /// Run from the sandbox root with PARITY_WORK and TESSERA_BIN relative to it.
    relative: bool,
    code: i32,
    then: Then,
}

const ROW: Row = Row {
    name: "",
    args: &[],
    vars: &[],
    unset: &[],
    shim: None,
    root_exists: false,
    relative: false,
    code: 0,
    then: Then::Ran(0),
};

#[test]
fn done_4_sh_drives_four_interleaved_cold_indexes_or_refuses() {
    let rows = [
        Row { name: "a full drive", ..ROW },
        Row { name: "the fork killed by a signal", vars: &["FAKE_FORK_SIGNAL"], then: Then::Ran(137), ..ROW },
        Row { name: "judged FAIL", vars: &["FAKE_JUDGED_FAIL"], code: 4, ..ROW },
        Row { name: "judged NOT RUN", vars: &["FAKE_NOT_RUN"], code: 6, ..ROW },
        Row {
            name: "off macOS",
            vars: &["FAKE_NOT_RUN"],
            unset: &["TESSERA_BIN"],
            shim: Some(("uname", "#!/bin/sh\necho Linux\n")),
            code: 6,
            then: Then::NotRun,
            ..ROW
        },
        Row { name: "relative PARITY_WORK and TESSERA_BIN", relative: true, ..ROW },
        Row {
            name: "prepare-corpus fails with 3",
            shim: Some(("git", "#!/bin/sh\nexit 3\n")),
            code: 1,
            then: Then::Stopped,
            ..ROW
        },
        Row { name: "the fork leaves a child holding its output", vars: &["FAKE_FORK_CHILD"], ..ROW },
        Row { name: "an argument", args: &["--work"], code: 2, then: Then::Stopped, ..ROW },
        Row { name: "the run root exists", root_exists: true, code: 2, then: Then::Stopped, ..ROW },
    ];
    // Each row runs and reports on its own; the test fails after the last, naming every failed row.
    let failed: Vec<&str> = rows
        .iter()
        .filter(|row| std::panic::catch_unwind(|| check_row(row)).is_err())
        .map(|row| row.name)
        .collect();
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

/// Runs the drive for `row` in a fresh sandbox and checks what it left.
fn check_row(row: &Row) {
    let name = row.name;
    let root = TestDir::new("done-4-sh");
    let corpus = build_sandbox(&root.path, &[]);
    let work = root.path.join("work");
    fs::create_dir_all(work.join("fork/dist/bin")).unwrap();
    fs::write(work.join("fork/.parity-built"), FORK_COMMIT).unwrap();
    fs::write(work.join("fork/dist/bin/codegraph.js"), FAKE_FORK).unwrap();
    fs::copy("/usr/bin/true", root.path.join("tessera-true")).unwrap();
    if row.root_exists {
        fs::create_dir_all(work.join("runs/done-4")).unwrap();
    }
    let env = drive_env(row, &root.path, &corpus);
    let cwd = if row.relative { root.path.as_path() } else { Path::new(".") };
    let out = run_sh_in(&root.path.join("crates/tessera/tests/parity/bin/done-4.sh"), row.args, &env, cwd);
    let children = kill_children(&root.path);
    assert_eq!(out.code, row.code, "{name}: {}{}", out.stdout, out.stderr);
    let ccjin = root.path.join("ccjin.log");
    let fork_exit = match row.then {
        Then::Stopped => {
            assert!(!ccjin.exists(), "{name}: the Rust step ran");
            assert!(!work.join("done-4").exists(), "{name}: the evidence folder was made");
            assert_eq!(work.join("runs").exists(), row.root_exists, "{name}: work/runs");
            return;
        }
        Then::NotRun => {
            assert_eq!(
                fs::read_to_string(work.join("done-4/runs.tsv")).unwrap(),
                "not-run\tdone-4 runs on macOS only (MISSION item 10): this machine is Linux\n",
                "{name}"
            );
            assert_eq!(fs::read_to_string(&ccjin).unwrap(), "run --live tessera-parity-done-4\n", "{name}");
            assert!(!work.join("runs").exists(), "{name}: work/runs");
            return;
        }
        Then::Ran(fork_exit) => fork_exit,
    };
    assert!(out.stdout.contains("done-4: judged"), "{name}: {}", out.stdout);
    assert_eq!(fs::read_to_string(&ccjin).unwrap(), "run --live tessera-parity-done-4\n", "{name}");
    assert!(!work.join("runs/done-4/run-1").exists(), "{name}: run-1 was not cleaned");
    let walls = assert_records(name, &work, fork_exit);
    // A relative PARITY_WORK is made absolute from the drive's working directory, its physical path.
    let base = if row.relative { fs::canonicalize(&work).unwrap() } else { work.clone() };
    assert_fork_env(name, &root.path, &base);
    if row.vars.contains(&"FAKE_FORK_CHILD") {
        assert_eq!(children, 2, "{name}: one child per fork run");
        assert!(walls.iter().all(|&wall| wall < CHILD_MS), "{name}: fork walls {walls:?}");
    }
}

/// The drive's environment for `row`: the sandbox's, TESSERA_BIN and two variables the drive must keep out, then the
/// row's own.
fn drive_env(row: &Row, root: &Path, corpus: &str) -> Vec<(String, String)> {
    let mut env = base_env(root, corpus);
    let bin = if row.relative { "tessera-true".to_string() } else { root.join("tessera-true").display().to_string() };
    set_var(&mut env, "TESSERA_BIN", &bin);
    if row.relative {
        set_var(&mut env, "PARITY_WORK", "work");
    }
    set_var(&mut env, "CODEGRAPH_BUILDER_EXIT_GRACE_MS", "0");
    set_var(&mut env, "TESSERA_PROBE", "1");
    for var in row.vars {
        set_var(&mut env, var, "1");
    }
    env.retain(|(k, _)| !row.unset.contains(&k.as_str()));
    if let Some((shim, body)) = row.shim {
        let dir = root.join("shim-bin");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(shim), body).unwrap();
        fs::set_permissions(dir.join(shim), fs::Permissions::from_mode(0o755)).unwrap();
        let path = env.iter().find(|(k, _)| k == "PATH").map(|(_, v)| v.clone()).unwrap_or_default();
        set_var(&mut env, "PATH", &format!("{}:{path}", dir.display()));
    }
    env
}

/// Kills every child the fake fork named, so the test leaves no process; returns how many there were.
fn kill_children(root: &Path) -> usize {
    let mut count = 0;
    for entry in fs::read_dir(root).unwrap() {
        let file = entry.unwrap().file_name().to_string_lossy().into_owned();
        if let Some(pid) = file.strip_prefix("child-") {
            std::process::Command::new("kill").arg(pid).status().unwrap();
            count += 1;
        }
    }
    count
}

/// Four runs, in order, with the fork's counts and `fork_exit`, Tessera's absent counts and exit 0, and user, sys and
/// peak RSS as each run's own time.txt holds them. Returns the fork runs' walls in milliseconds.
fn assert_records(row: &str, work: &Path, fork_exit: i32) -> Vec<u64> {
    let text = fs::read_to_string(work.join("done-4/runs.tsv")).unwrap();
    let Ok(ColdIndexRuns::Ran(runs)) = read_run_records(&text) else { panic!("{row}: {text}") };
    assert_eq!(runs.len(), 4, "{row}: {text}");
    // A fork killed before it printed has no counts to read.
    let fork_counts = if fork_exit == 0 { [Some(3), Some(1234), Some(56)] } else { [None; 3] };
    let expected = [
        (1, Side::Fork, fork_exit, fork_counts),
        (2, Side::Tessera, 0, [None; 3]),
        (3, Side::Tessera, 0, [None; 3]),
        (4, Side::Fork, fork_exit, fork_counts),
    ];
    let mut walls = Vec::new();
    for (run, (order, side, exit, counts)) in runs.iter().zip(expected) {
        assert_eq!((run.order, run.side, run.exit), (order, side, exit), "{row}: {run:?}");
        assert_eq!([run.files, run.nodes, run.edges], counts, "{row}: {run:?}");
        let name = if side == Side::Fork { "fork" } else { "tessera" };
        let time = fs::read_to_string(work.join(format!("done-4/run-{order}-{name}/time.txt"))).unwrap();
        let measures = (run.user_s.clone(), run.sys_s.clone(), run.peak_rss_bytes);
        assert_eq!(measures, time_measures(&time), "{row}: run {order}: {time}");
        if side == Side::Fork {
            walls.push(run.wall_ms);
        }
    }
    walls
}

/// User and sys CPU seconds and the peak RSS in a /usr/bin/time -l output: the line `<real> real <user> user <sys>
/// sys` and the first token of the `maximum resident set size` line.
fn time_measures(time: &str) -> (String, String, u64) {
    let cpu = time
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>())
        .find(|t| t.len() == 6 && t[1] == "real" && t[3] == "user" && t[5] == "sys")
        .unwrap();
    let rss = time.lines().find(|l| l.contains("maximum resident set size")).unwrap();
    (cpu[2].to_string(), cpu[4].to_string(), rss.split_whitespace().next().unwrap().parse().unwrap())
}

/// The fork's two runs saw only the drive's settings among CODEGRAPH_* and TESSERA_* variables, each run its own
/// HOME and state dir under `work`.
fn assert_fork_env(row: &str, root: &Path, work: &Path) {
    let mut homes = Vec::new();
    let mut states = Vec::new();
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if !path.file_name().unwrap().to_string_lossy().starts_with("fork-env-") {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        let names: Vec<&str> = text.lines().filter_map(|l| l.split_once('=')).map(|(k, _)| k).collect();
        assert_eq!(
            names,
            ["HOME", "CODEGRAPH_NO_UPDATE_CHECK", "CODEGRAPH_STATE_DIR", "CODEGRAPH_TELEMETRY"],
            "{row}: {text}"
        );
        let value = |key: &str| text.lines().find_map(|l| l.strip_prefix(key)).unwrap().to_string();
        homes.push(value("HOME="));
        states.push(value("CODEGRAPH_STATE_DIR="));
    }
    homes.sort();
    states.sort();
    let at = |rel: &str| work.join(rel).display().to_string();
    assert_eq!(homes, [at("runs/done-4/run-1/home"), at("runs/done-4/run-4/home")], "{row}");
    assert_eq!(states, [at("runs/done-4/run-1/state"), at("runs/done-4/run-4/state")], "{row}");
}
