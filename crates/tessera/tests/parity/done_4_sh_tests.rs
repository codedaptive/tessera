//! bin/done-4.sh, the Done 4 drive, on macOS: four interleaved cold indexes (fork, tessera, tessera, fork), each
//! written as one run record (done/cold_index/read_run_records.rs has the schema), with the caller's other
//! CODEGRAPH_* and TESSERA_* variables kept out of the indexing command, then
//! the Rust step as its own ccjin check; an argument or an existing run root is refused (exit 2) before anything runs.
//! The fork is a fake codegraph.js that prints both summary lines and records its environment;
//! Tessera is a copy of the stripped /usr/bin/true, which prints nothing.
//! The drive runs only on macOS, so the whole file is macOS only.
#![cfg(target_os = "macos")]
use std::fs;
use std::path::Path;

use crate::cleanup::{base_env, build_sandbox, run_sh, set_var, FORK_COMMIT};
use crate::test_dir::TestDir;

/// The fake fork: writes HOME and its CODEGRAPH_* and TESSERA_* variables to `$FAKE_DIR/fork-env-<pid>`, then
/// prints the two summary lines, or with FAKE_FORK_SIGNAL set dies of SIGKILL first.
const FAKE_FORK: &str = r#"const fs = require('fs');
const names = Object.keys(process.env).filter((k) => /^(CODEGRAPH|TESSERA)_/.test(k)).sort();
const lines = [`HOME=${process.env.HOME}`, ...names.map((k) => `${k}=${process.env[k]}`)];
fs.writeFileSync(`${process.env.FAKE_DIR}/fork-env-${process.pid}`, lines.join('\n') + '\n');
if (process.env.FAKE_FORK_SIGNAL) process.kill(process.pid, 'SIGKILL');
console.log('◆  Indexed 3 files');
console.log('●  1,234 nodes, 56 edges in 1s');
"#;

/// A row: its name, the drive's arguments, FAKE_FORK_SIGNAL set, the run root made before the drive, the exit, and
/// the exit recorded for the fork runs (None: refused, no records).
type Row = (&'static str, &'static [&'static str], bool, bool, i32, Option<&'static str>);

#[test]
fn done_4_sh_drives_four_interleaved_cold_indexes_or_refuses() {
    let rows: [Row; 4] = [
        ("a full drive", &[], false, false, 0, Some("0")),
        ("the fork killed by a signal", &[], true, false, 0, Some("137")),
        ("an argument", &["--work"], false, false, 2, None),
        ("the run root exists", &[], false, true, 2, None),
    ];
    for (row, args, signal, root_exists, code, fork_exit) in rows {
        let root = TestDir::new("done-4-sh");
        let corpus = build_sandbox(&root.path, &[]);
        let work = root.path.join("work");
        fs::create_dir_all(work.join("fork/dist/bin")).unwrap();
        fs::write(work.join("fork/.parity-built"), FORK_COMMIT).unwrap();
        fs::write(work.join("fork/dist/bin/codegraph.js"), FAKE_FORK).unwrap();
        let bin = root.path.join("tessera-true");
        fs::copy("/usr/bin/true", &bin).unwrap();
        if root_exists {
            fs::create_dir_all(work.join("runs/done-4")).unwrap();
        }
        let mut env = base_env(&root.path, &corpus);
        set_var(&mut env, "TESSERA_BIN", &bin.display().to_string());
        set_var(&mut env, "CODEGRAPH_BUILDER_EXIT_GRACE_MS", "0");
        set_var(&mut env, "TESSERA_PROBE", "1");
        if signal {
            set_var(&mut env, "FAKE_FORK_SIGNAL", "1");
        }
        let out = run_sh(&root.path.join("crates/tessera/tests/parity/bin/done-4.sh"), args, &env);
        assert_eq!(out.code, code, "{row}: {}{}", out.stdout, out.stderr);
        let Some(fork_exit) = fork_exit else {
            assert!(!root.path.join("ccjin.log").exists(), "{row}: the Rust step ran");
            assert!(!work.join("done-4").exists(), "{row}: the evidence folder was made");
            assert_eq!(work.join("runs").exists(), root_exists, "{row}: work/runs");
            continue;
        };
        assert!(out.stdout.contains("done-4: judged"), "{row}: {}", out.stdout);
        assert_eq!(
            fs::read_to_string(root.path.join("ccjin.log")).unwrap(),
            "run --live tessera-parity-done-4\n",
            "{row}"
        );
        assert!(!work.join("runs/done-4/run-1").exists(), "{row}: run-1 was not cleaned");
        assert_records(row, &work, fork_exit);
        assert_fork_env(row, &root.path, &work);
    }
}

/// Four run lines, in order, with the fork's counts and `fork_exit`, Tessera's `-` counts and exit 0, and measures in
/// the schema's form.
fn assert_records(row: &str, work: &Path, fork_exit: &str) {
    let text = fs::read_to_string(work.join("done-4/runs.tsv")).unwrap();
    let runs: Vec<Vec<&str>> =
        text.lines().filter(|l| l.starts_with("run\t")).map(|l| l.split('\t').collect()).collect();
    assert_eq!(runs.len(), 4, "{row}: {text}");
    // A fork killed before it printed has no counts to read.
    let fork_counts = if fork_exit == "0" { ["3", "1234", "56"] } else { ["-", "-", "-"] };
    let expected = [
        ("1", "fork", fork_exit, fork_counts),
        ("2", "tessera", "0", ["-", "-", "-"]),
        ("3", "tessera", "0", ["-", "-", "-"]),
        ("4", "fork", fork_exit, fork_counts),
    ];
    for (fields, (order, side, exit, counts)) in runs.iter().zip(expected) {
        assert_eq!(fields.len(), 13, "{row}: {fields:?}");
        assert_eq!(&fields[1..4], &[order, side, exit], "{row}: {fields:?}");
        assert_eq!(&fields[10..13], &counts, "{row}: {fields:?}");
        let (secs, millis) = fields[4].split_once('.').unwrap_or_default();
        assert!(digits(secs) && millis.len() == 3 && digits(millis), "{row}: wall {}", fields[4]);
        assert!(!fields[5].is_empty() && !fields[6].is_empty(), "{row}: user/sys {fields:?}");
        assert!(digits(fields[7]), "{row}: rss {}", fields[7]);
        for load in &fields[8..10] {
            assert!(!load.is_empty() && !load.contains(['{', '}']), "{row}: load {load}");
        }
    }
}

/// The fork's two runs saw only the drive's settings among CODEGRAPH_* and TESSERA_* variables, each run its own
/// HOME and state dir.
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

fn digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}
