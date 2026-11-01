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
