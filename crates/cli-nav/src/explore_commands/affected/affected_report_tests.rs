//! The affected command's no-files notice and `--filter` compile, both reached before the project is opened.

use super::affected_report::affected_report;
use crate::nav_commands::support::NavArgs;
use ::cli_support::ASCII_GLYPHS;

fn options(pairs: &[(&str, &str)]) -> NavArgs {
    NavArgs {
        options: pairs.iter().map(|(key, value)| ((*key).to_string(), (*value).to_string())).collect(),
        positionals: Vec::new(),
    }
}

/// Runs with an opener that fails the test, since these paths never open the project: the result, stdout and
/// stderr.
fn run(changed: &[&str], pairs: &[(&str, &str)]) -> (Result<(), String>, String, String) {
    let changed: Vec<String> = changed.iter().map(|file| (*file).to_string()).collect();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let result = affected_report(&changed, &options(pairs), &ASCII_GLYPHS, &mut out, &mut err, &|| panic!("the project was opened"));
    (result, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn zut_no_files_prints_the_info_line() {
    assert_eq!(run(&[], &[]),
        (Ok(()), format!("{} No files provided. Use file arguments or --stdin.\n", ASCII_GLYPHS.info), String::new()));
}

#[test]
fn zut_no_files_under_quiet_prints_nothing() {
    assert_eq!(run(&[], &[("--quiet", "")]), (Ok(()), String::new(), String::new()));
}

#[test]
fn zut_no_files_stops_before_the_filter_is_compiled() {
    assert_eq!(run(&[], &[("--quiet", ""), ("--filter", "[")]), (Ok(()), String::new(), String::new()));
}

#[test]
fn zut_malformed_filter_fails_before_the_project_is_opened() {
    let (result, out, err) = run(&["src/a.ts"], &[("--filter", "[")]);
    let message = result.unwrap_err();
    assert!(message.starts_with("Invalid --filter pattern \"[\": "), "{message}");
    assert_eq!((out.as_str(), err.as_str()), ("", ""));
}
