//! Each drive script starts its Rust step as its own ccjin check (jin.toml), so the step leaves a receipt:
//! run-harness.sh runs tessera-parity-normalise, compare.sh tessera-parity-compare, judge-scenarios.sh
//! tessera-parity-scenarios and lang-harness.sh tessera-parity-lang, each with `ccjin run --live`. The sandbox's fake
//! ccjin logs each call to `<root>/ccjin.log`.
use std::fs;

use crate::cleanup::{base_env, build_sandbox, run_sh, FORK_COMMIT};
use crate::test_dir::TestDir;

// lang-harness.sh's exit when every sample is skipped (MISSION Done 3); its Rust step still runs.
const ALL_SKIPPED_EXIT: i32 = 6;

#[test]
fn each_drive_script_runs_its_rust_step_as_its_own_ccjin_check() {
    // (script, its arguments, its exit, the call the fake ccjin must log). The sandbox has no LANG_TEST_DIR, so
    // lang-harness.sh fork skips every sample and exits 6.
    let cases = [
        ("run-harness.sh", "tessera --only-queries", 0, "run --live tessera-parity-normalise\n"),
        ("compare.sh", "<left> <right>", 0, "run --live tessera-parity-compare\n"),
        ("judge-scenarios.sh", "<left> <right>", 0, "run --live tessera-parity-scenarios\n"),
        ("lang-harness.sh", "fork", ALL_SKIPPED_EXIT, "run --live tessera-parity-lang\n"),
    ];
    for (name, args, code, expected) in cases {
        let root = TestDir::new("check-ids");
        let commit = build_sandbox(&root.path, &[]);
        let (left, right) = (root.path.join("left"), root.path.join("right"));
        fs::create_dir_all(&left).unwrap();
        fs::create_dir_all(&right).unwrap();
        fs::create_dir_all(root.path.join("work/fork")).unwrap();
        fs::write(root.path.join("work/fork/.parity-built"), FORK_COMMIT).unwrap();
        let (left, right) = (left.display().to_string(), right.display().to_string());
        let args: Vec<&str> = args
            .split(' ')
            .map(|arg| match arg {
                "<left>" => left.as_str(),
                "<right>" => right.as_str(),
                other => other,
            })
            .collect();
        let script = root.path.join("crates/tessera/tests/parity/bin").join(name);
        let out = run_sh(&script, &args, &base_env(&root.path, &commit));
        assert_eq!(out.code, code, "{name}: {}{}", out.stdout, out.stderr);
        let log = fs::read_to_string(root.path.join("ccjin.log")).unwrap_or_default();
        assert_eq!(log, expected, "{name}");
    }
}
