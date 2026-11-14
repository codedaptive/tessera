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

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

#[test]
fn zit_every_version_spelling_reaches_the_version_command() {
    // Fork 4fdda779 __tests__/cli-version.test.ts: version, -v, -version, --version and -V. Before the arms each was
    // an unknown command or option (1).
    for spelling in ["version", "-v", "-version", "--version", "-V"] {
        assert_eq!(run(args(&[spelling])), 0, "{spelling}");
    }
}

#[test]
fn zit_the_version_flags_ignore_what_follows_but_the_subcommand_does_not() {
    // The fork intercepts -v and -version as the first argument before parsing (codegraph.ts:170-173); the
    // `version` subcommand takes no arguments (version_command.rs).
    assert_eq!(run(args(&["-v", "extra"])), 0);
    assert_eq!(run(args(&["--version", "extra"])), 0);
    assert_eq!(run(args(&["version", "extra"])), 1);
}

#[test]
fn zit_a_trailing_v_is_the_subcommands_flag_not_the_version() {
    // Fork cli-version.test.ts: `index -v <dir>` is index's --verbose; with no index under `/` it fails (1).
    assert_eq!(run(args(&["index", "-v", "/tessera-cli-run-tests-no-index"])), 1);
}

#[test]
fn zit_unlock_reaches_the_unlock_command() {
    // Before the arm, `unlock` was an unknown command (1); its help needs no index and answers 0.
    assert_eq!(run(args(&["unlock", "--help"])), 0);
}
