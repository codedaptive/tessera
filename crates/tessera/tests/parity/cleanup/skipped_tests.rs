//! The harness's skip path from a sandbox, against the fake adapter (FAKE_SKIP, fixtures/fake_tool.sh). A query the
//! adapter skips (exit 4) leaves no answer file, and its row (tool, id, the reason from the last stderr line) goes to
//! `<out>/skipped.tsv` (C3) with the scenarios --only-queries left out. Tessera's index answer is retained.
//! A run with nothing skipped leaves no skipped.tsv. lang-harness.sh rejects tessera --mcp up front and runs tessera.
use std::fs;
use std::path::Path;

use crate::test_dir::TestDir;

use super::{base_env, build_sandbox, run_sh, set_var, ShRun, FORK_COMMIT};

const QUERIES: &str = "# two queries\nnode\tmcp-client\tMcpClient\nsearch\tdaemon-http\tDaemonHttp\t-l\t5\n";

fn harness(root: &Path, args: &[&str], env: &[(String, String)]) -> ShRun {
    run_sh(&root.join("crates/tessera/tests/parity/bin/run-harness.sh"), args, env)
}

/// A sandbox with the two-query set, the scenario sync-after-edits copied in, and the fake skipping every search.
fn skip_setup(root: &Path) -> Vec<(String, String)> {
    let commit = build_sandbox(root, &["sync-after-edits"]);
    fs::write(root.join("crates/tessera/tests/parity/queries.tsv"), QUERIES).unwrap();
    let mut env = base_env(root, &commit);
    set_var(&mut env, "FAKE_SKIP", "search");
    env
}

#[test]
fn skipped_a_query_the_adapter_skips_has_no_answer_and_a_skipped_tsv_row() {
    let root = TestDir::new("skipped-run");
    let env = skip_setup(&root.path);
    let out = harness(&root.path, &["tessera", "--only-queries"], &env);
    assert_eq!(out.code, 0, "run-harness failed: {}{}", out.stdout, out.stderr);
    let answers = root.path.join("work/answers/tessera");
    assert!(answers.join("node/mcp-client.txt").exists(), "the answered query has no answer file");
    assert!(
        !answers.join("search/daemon-http.txt").exists(),
        "the skipped query left an answer file"
    );
    let text = fs::read_to_string(answers.join("skipped.tsv")).expect("skipped.tsv in the out set");
    let mut lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.first(), Some(&"# tool\tquery\treason"), "{text}");
    lines.remove(0);
    lines.sort();
    assert_eq!(
        lines,
        vec![
            "scenarios\tsync-after-edits\tnot run (--only-queries)",
            "search\tdaemon-http\tnot served: search",
        ],
        "{text}"
    );
}

#[test]
fn skipped_a_tessera_run_keeps_the_index_answer_under_raw_and_out() {
    let root = TestDir::new("skipped-cold");
    let env = skip_setup(&root.path);
    let out = harness(&root.path, &["tessera", "--only-queries"], &env);
    assert_eq!(out.code, 0, "run-harness failed: {}{}", out.stdout, out.stderr);
    let run = root.path.join("work/runs/tessera");
    assert!(run.join("raw/index/build.txt").exists(), "the index answer is missing under raw/");
    assert!(root.path.join("work/answers/tessera/index/build.txt").exists(), "the normalised index answer is missing");
    assert!(!run.join("cold-build.txt").exists(), "the obsolete cold-build answer remains");
}

#[test]
fn skipped_a_run_with_nothing_skipped_removes_an_old_skipped_tsv() {
    let root = TestDir::new("skipped-none");
    let commit = build_sandbox(&root.path, &[]);
    fs::write(root.path.join("crates/tessera/tests/parity/queries.tsv"), QUERIES).unwrap();
    fs::create_dir_all(root.path.join("work/fork")).unwrap();
    fs::write(root.path.join("work/fork/.parity-built"), FORK_COMMIT).unwrap();
    let out_dir = root.path.join("out");
    fs::create_dir_all(&out_dir).unwrap();
    fs::write(out_dir.join("skipped.tsv"), "# tool\tquery\treason\nnode\told\tstale\n").unwrap();
    let env = base_env(&root.path, &commit);
    let out_arg = out_dir.display().to_string();
    let out = harness(&root.path, &["fork", "--only-queries", "--out", &out_arg], &env);
    assert_eq!(out.code, 0, "run-harness failed: {}{}", out.stdout, out.stderr);
    assert!(out_dir.join("search/daemon-http.txt").exists(), "the run wrote no answers");
    assert!(
        !out_dir.join("skipped.tsv").exists(),
        "a run with nothing skipped kept the old skipped.tsv"
    );
}

#[test]
fn skipped_lang_harness_rejects_tessera_mcp_with_exit_2_and_runs_tessera_without_a_refusal() {
    let root = TestDir::new("skipped-lang");
    let commit = build_sandbox(&root.path, &[]);
    // lang-harness tessera requires a release TESSERA_BIN (bin/lib.sh require_release_bin: `nm -U` lists no local
    // symbol). /usr/bin/true is a stripped Mach-O that exits 0 for any arguments, so a copy of it passes the gate.
    let bin = root.path.join("tessera-bin");
    fs::copy("/usr/bin/true", &bin).unwrap();
    let nm = std::process::Command::new("nm").arg("-U").arg(&bin).output().expect("nm runs");
    let syms = String::from_utf8_lossy(&nm.stdout);
    let local = syms.lines().find(|l| {
        let mut f = l.split_whitespace();
        let addr = f.next().is_some_and(|a| a.chars().all(|c| c.is_ascii_hexdigit()));
        addr && f.next().is_some_and(|t| t.len() == 1 && t.chars().all(|c| c.is_ascii_lowercase()))
    });
    assert!(
        nm.status.success() && local.is_none(),
        "precondition: a copy of /usr/bin/true must be stripped (nm -U readable, no local symbol) to stand in for a \
         release TESSERA_BIN; nm exit {:?}, first local symbol {local:?}",
        nm.status.code()
    );
    let mut env = base_env(&root.path, &commit);
    set_var(&mut env, "TESSERA_BIN", &bin.display().to_string());
    let script = root.path.join("crates/tessera/tests/parity/bin/lang-harness.sh");
    let out = run_sh(&script, &["tessera", "--mcp"], &env);
    assert_eq!(out.code, 2, "lang-harness tessera --mcp: {}{}", out.stdout, out.stderr);
    assert!(
        !root.path.join("work/runs").exists(),
        "lang-harness tessera --mcp created a run root"
    );
    // The sandbox's LANG_TEST_DIR does not exist, so rust is no-location (SKIPPED) and the Rust step's stand-in
    // (fixtures/zone_stand_in.sh) counts no failure: the run ends 0, having created its root and run rust.
    let out = run_sh(&script, &["tessera", "rust"], &env);
    assert_eq!(out.code, 0, "lang-harness tessera rust: {}{}", out.stdout, out.stderr);
    assert!(
        root.path.join("work/runs/lang-tessera").is_dir(),
        "lang-harness tessera created no run root: {}{}",
        out.stdout,
        out.stderr
    );
    // The harness's own per-language line (its loop echo), not the sandbox stand-in's judge output.
    assert!(
        out.stdout.lines().any(|l| l == "  rust: no-location"),
        "lang-harness tessera did not run rust: {}",
        out.stdout
    );
}
