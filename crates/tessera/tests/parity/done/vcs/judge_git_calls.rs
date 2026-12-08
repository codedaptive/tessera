//! Judges the git trace for Done 9 (b): ccting's git child processes all come from ccvcslib.
use std::collections::BTreeMap;

use super::{attribute_git_call, Attribution, GitCall};
use crate::done::Assertion;

/// Where crates/vcs spawns git, the site of a CratesVcs call.
const CRATES_VCS_SPAWN: &str = "crates/vcs/src/git_run_with_input.rs:42";

/// Assertions 9b1 and 9b2 over `calls`, counting only calls with "ccting" in their ancestor chain (the script's own
/// git calls are not ccting's). 9b1 passes when at least one was seen: with none, the shim saw nothing and the
/// process check proves nothing. 9b2 passes when every one is ccvcslib's; its evidence groups the ccvcslib calls by
/// subcommand with counts (by design), then gives each other call's arguments and attribution. A CratesVcs call is
/// owned by sync at crates/vcs's spawn; an Unattributed one by "unknown".
pub fn judge_git_calls(calls: &[GitCall]) -> Vec<Assertion> {
    let ccting: Vec<&GitCall> = calls.iter().filter(|call| call.chain.iter().any(|name| name == "ccting")).collect();
    let seen = Assertion {
        id: "9b1".into(),
        pass: !ccting.is_empty(),
        evidence: format!("{} git calls from ccting seen by the shim", ccting.len()),
        owner: "parity".into(),
        site: "crates/tessera/tests/parity/bin/done-9.sh:1".into(),
    };
    let mut by_subcommand: BTreeMap<String, usize> = BTreeMap::new();
    let mut failures = Vec::new();
    let (mut crates_vcs, mut unattributed) = (false, false);
    for call in &ccting {
        match attribute_git_call(&call.args) {
            Attribution::Ccvcslib(name) => *by_subcommand.entry(name).or_default() += 1,
            Attribution::CratesVcs => {
                crates_vcs = true;
                failures.push(format!("git {} (crates/vcs)", call.args.join(" ")));
            }
            Attribution::Unattributed => {
                unattributed = true;
                failures.push(format!("git {} (unattributed)", call.args.join(" ")));
            }
        }
    }
    let counts: Vec<String> = by_subcommand.iter().map(|(name, n)| format!("{name} {n}")).collect();
    let mut evidence = format!(
        "ccvcslib calls by subcommand (by design: ccvcslib spawns git, git_run_with_input.rs:35 of v0.2.1): {}",
        if counts.is_empty() { "none".to_string() } else { counts.join(", ") }
    );
    if !failures.is_empty() {
        evidence.push_str(&format!("; {} calls outside ccvcslib: {}", failures.len(), failures.join("; ")));
    }
    let owner = [(crates_vcs, "sync"), (unattributed, "unknown")]
        .iter()
        .filter(|(found, _)| *found)
        .map(|(_, lane)| *lane)
        .collect::<Vec<_>>()
        .join(", ");
    let site = if crates_vcs { CRATES_VCS_SPAWN } else if unattributed { "unknown" } else { "" };
    let only_ccvcslib = Assertion { id: "9b2".into(), pass: failures.is_empty(), evidence, owner, site: site.into() };
    vec![seen, only_ccvcslib]
}
