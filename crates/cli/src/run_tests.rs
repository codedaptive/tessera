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
