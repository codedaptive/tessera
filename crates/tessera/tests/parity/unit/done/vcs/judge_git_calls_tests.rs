use crate::done::vcs::{judge_git_calls, GitCall};
use crate::done::Assertion;

fn call(chain: &[&str], args: &[&str]) -> GitCall {
    GitCall { chain: chain.iter().map(|s| s.to_string()).collect(), args: args.iter().map(|s| s.to_string()).collect() }
}

fn assertion(id: &str, pass: bool, evidence: &str, owner: &str, site: &str) -> Assertion {
    Assertion { id: id.into(), pass, evidence: evidence.into(), owner: owner.into(), site: site.into() }
}

const SHIM: &str = "crates/tessera/tests/parity/bin/done-9.sh:1";
const BY_DESIGN: &str = "ccvcslib calls by subcommand (by design: ccvcslib spawns git, git_run_with_input.rs:35 of v0.2.1): ";

#[test]
fn zut_judge_git_calls() {
    for (case, calls, want) in [
        ("no ccting call: the shim saw nothing", vec![call(&["sh", "zsh"], &["fetch"]), call(&["ccting-x"], &["init"])],
            vec![
                assertion("9b1", false, "0 git calls from ccting seen by the shim", "parity", SHIM),
                assertion("9b2", true, &format!("{BY_DESIGN}none"), "", ""),
            ]),
        ("only ccvcslib calls, counted by subcommand",
            vec![
                call(&["ccting", "launchd"], &["status", "-z"]),
                call(&["sh", "ccting"], &["-c", "a=b", "rev-parse", "HEAD"]),
                call(&["ccting"], &["status"]),
                call(&["sh", "zsh"], &["fetch"]),
            ],
            vec![
                assertion("9b1", true, "3 git calls from ccting seen by the shim", "parity", SHIM),
                assertion("9b2", true, &format!("{BY_DESIGN}rev-parse 1, status 2"), "", ""),
            ]),
        ("a crates/vcs call and an unattributed one fail",
            vec![
                call(&["ccting"], &["--literal-pathspecs", "ls-files", "--", "a.rs"]),
                call(&["ccting"], &["diff"]),
                call(&["ccting"], &["fetch", "origin"]),
            ],
            vec![
                assertion("9b1", true, "3 git calls from ccting seen by the shim", "parity", SHIM),
                assertion("9b2", false, &format!("{BY_DESIGN}diff 1; 2 calls outside ccvcslib: git --literal-pathspecs \
                    ls-files -- a.rs (crates/vcs); git fetch origin (unattributed)"), "sync, unknown",
                    "crates/vcs/src/git_run_with_input.rs:42"),
            ]),
        ("an unattributed call alone",
            vec![call(&["ccting"], &["fetch"])],
            vec![
                assertion("9b1", true, "1 git calls from ccting seen by the shim", "parity", SHIM),
                assertion("9b2", false, &format!("{BY_DESIGN}none; 1 calls outside ccvcslib: git fetch (unattributed)"),
                    "unknown", "unknown"),
            ]),
    ] {
        assert_eq!(judge_git_calls(&calls), want, "{case}");
    }
}
