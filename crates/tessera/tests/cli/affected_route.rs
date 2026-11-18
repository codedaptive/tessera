//! `affected` reaches its own command through `cli::run`'s stdin route, across the cli and cli-nav crates (moved from
//! crates/cli/src/run_tests.rs, Nagatha cli-wire-explore-context-affected#3).

#[test]
fn rit_affected_dispatches_through_its_stdin_route() {
    // Before the arm, `affected` was an unknown command (1); its help needs no index and reads no stdin, and answers 0.
    // A missing or misordered stdin_route line in run.rs falls to the unknown-command arm and fails here.
    assert_eq!(::cli::run(vec!["affected".to_string(), "--help".to_string()]), 0);
}
