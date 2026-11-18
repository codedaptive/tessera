use super::run;

#[test]
fn no_command_or_an_unknown_command_fails() {
    assert_eq!(run(vec![]), 1);
    assert_eq!(run(vec!["bogus".to_string()]), 1);
    assert_eq!(run(vec!["--mcp".to_string()]), 1);
}

#[test]
fn serve_without_mcp_succeeds_without_reading_stdin() {
    assert_eq!(run(vec!["serve".to_string()]), 0);
}

#[test]
fn botlink_runs_the_botlink_command() {
    assert_eq!(run(vec!["botlink".to_string(), "fetch".to_string()]), 64);
}

#[test]
fn color_flags_are_removed_before_dispatch() {
    // An unknown option also gives 1; crates/tessera/tests/cli/nav/listing.rs compares the full outcome with no arguments.
    assert_eq!(run(vec!["--no-color".to_string()]), 1);
    assert_eq!(run(vec!["--color".to_string(), "--no-color".to_string()]), 1);
    assert_eq!(run(vec!["bogus".to_string(), "--color".to_string()]), 1);
}

#[test]
fn status_and_checkpoint_dispatch_to_their_commands() {
    // Before the arms, both were unknown commands (1); help needs no index and answers 0.
    assert_eq!(run(vec!["status".to_string(), "--help".to_string()]), 0);
    assert_eq!(run(vec!["checkpoint".to_string(), "--help".to_string()]), 0);
}

#[test]
fn status_and_checkpoint_each_reach_their_own_command() {
    // A path with no index, under `/` so no ancestor holds one: status prints its not-initialized answer and exits 0
    // (status_command.rs run_status), checkpoint refuses with exit 1 (checkpoint_command.rs is_initialized), so
    // swapped arms fail here.
    let missing = "/tessera-cli-run-tests-no-index".to_string();
    assert_eq!(run(vec!["status".to_string(), missing.clone()]), 0);
    assert_eq!(run(vec!["checkpoint".to_string(), missing]), 1);
}

#[test]
fn help_words_dispatch_through_the_help_route() {
    // Before the arms, `--help`, `-h` and `help` were an unknown option or command (1).
    assert_eq!(run(vec!["--help".to_string()]), 0);
    assert_eq!(run(vec!["-h".to_string()]), 0);
    assert_eq!(run(vec!["help".to_string()]), 0);
    // `help node` is `node --help` (0); `help bogus` is the unknown command error (1).
    assert_eq!(run(vec!["help".to_string(), "node".to_string()]), 0);
    assert_eq!(run(vec!["help".to_string(), "bogus".to_string()]), 1);
}

#[test]
fn affected_dispatches_through_its_stdin_route() {
    // Before the arm, `affected` was an unknown command (1); its help needs no index and reads no stdin, and answers 0.
    // A missing or misordered stdin_route line in run.rs falls to the unknown-command arm and fails here.
    assert_eq!(run(vec!["affected".to_string(), "--help".to_string()]), 0);
}
