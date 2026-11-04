//! The fork's `node` arguments for `codegraph_node` (`codegraph.ts:1787-1806`): `--file` is file mode, and a name
//! beside it other than the file pins a symbol with its body; else a name holding `/` or `\` is a file read (back
//! slashes made forward) and any other name a symbol with its body; a set `--offset`/`--limit` passes
//! `parseInt`'s positive result; `--symbols-only` passes `symbolsOnly`. Keys in the fork's insertion order.

use super::node_args;
use crate::cli::nav_commands::support::NavArgs;

fn args(name: Option<&str>, options: &[(&str, &str)]) -> String {
    let parsed = NavArgs {
        options: options.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        positionals: name.into_iter().map(String::from).collect(),
    };
    serde_json::to_string(&node_args(&parsed)).unwrap()
}

#[test]
fn a_bare_name_is_a_symbol_with_its_body() {
    assert_eq!(args(Some("parseToken"), &[]), r#"{"symbol":"parseToken","includeCode":true}"#);
    assert_eq!(args(Some("Left.run"), &[]), r#"{"symbol":"Left.run","includeCode":true}"#);
}

#[test]
fn a_name_with_a_separator_is_a_file_read_with_forward_slashes() {
    assert_eq!(args(Some("src/auth.ts"), &[]), r#"{"file":"src/auth.ts"}"#);
    assert_eq!(args(Some("src\\auth\\session.ts"), &[]), r#"{"file":"src/auth/session.ts"}"#);
}

#[test]
fn the_file_option_is_file_mode_and_another_name_pins_a_symbol_in_it() {
    assert_eq!(args(None, &[("--file", "a.ts")]), r#"{"file":"a.ts"}"#);
    assert_eq!(args(Some("a.ts"), &[("--file", "a.ts")]), r#"{"file":"a.ts"}"#);
    assert_eq!(
        args(Some("util"), &[("--file", "src\\a.ts")]),
        r#"{"file":"src\\a.ts","symbol":"util","includeCode":true}"#,
        "the option is passed as given"
    );
}

#[test]
fn empty_values_are_unset() {
    assert_eq!(args(Some(""), &[]), "{}");
    assert_eq!(args(Some("util"), &[("--file", "")]), r#"{"symbol":"util","includeCode":true}"#);
    assert_eq!(args(Some("a.ts"), &[("--offset", ""), ("--limit", "")]), r#"{"symbol":"a.ts","includeCode":true}"#);
}

#[test]
fn offset_limit_and_symbols_only_follow_the_mode_in_the_forks_key_order() {
    let parsed = NavArgs {
        options: [("--symbols-only", "true"), ("--limit", "20"), ("--offset", "5x")]
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
        positionals: vec!["src/a.ts".into()],
    };
    let handler = node_args(&parsed);
    assert_eq!(handler.keys().map(String::as_str).collect::<Vec<_>>(), ["file", "offset", "limit", "symbolsOnly"]);
    // The handler reads a number; 5 and 5.0 are the same JavaScript number.
    assert_eq!((handler["offset"].as_f64(), handler["limit"].as_f64()), (Some(5.0), Some(20.0)));
    assert_eq!((&handler["file"], &handler["symbolsOnly"]), (&serde_json::json!("src/a.ts"), &serde_json::json!(true)));
}
