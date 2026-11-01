use super::{parse_bot_args, BotRequest, BotVerb};
use serde_json::json;
use std::path::PathBuf;
use crate::shared::PROGRAM_NAME;

#[test]
fn executable_hints_use_program_name_in_botlink_usage_errors() {
    let usage = format!(
        "usage: {PROGRAM_NAME} botlink ping | list | call <tool> ['<json object>'] [--args '<json object>'] \
         [--<key> <value>]... | rpc ['<json-rpc frame>'], each with an optional --socket <socket path>"
    );
    for (args, reason) in [
        (&[][..], "botlink needs an operation."),
        (&["fetch"], "unknown botlink operation 'fetch'."),
        (&["call"], "'botlink call' needs a tool name."),
        (&["call", "--limit"], "'botlink call' needs a tool name."),
        (&["ping", "extra"], "unexpected argument 'extra' for 'botlink ping'."),
        (&["rpc", "--frame"], "unexpected argument '--frame' for 'botlink rpc'."),
    ] {
        assert_eq!(parse(args).unwrap_err(), format!("{reason} {usage}"));
    }
}

fn parse(args: &[&str]) -> Result<BotRequest, String> {
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    parse_bot_args(&args)
}

#[test]
fn the_four_verbs_parse() {
    assert_eq!(parse(&["ping"]).unwrap().verb, BotVerb::Ping);
    assert_eq!(parse(&["list"]).unwrap().verb, BotVerb::List);
    assert_eq!(
        parse(&["call", "explore", r#"{"projectPath":"/r"}"#, "--limit", "2"])
            .unwrap()
            .verb,
        BotVerb::Call {
            tool: "explore".into(),
            arguments: json!({"projectPath": "/r", "limit": 2})
        }
    );
    assert_eq!(
        parse(&["rpc", r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#])
            .unwrap()
            .verb,
        BotVerb::Rpc {
            frame: Some(r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#.into())
        }
    );
    assert_eq!(parse(&["rpc"]).unwrap().verb, BotVerb::Rpc { frame: None });
}

#[test]
fn socket_is_taken_from_anywhere_after_the_verb() {
    let want = Some(PathBuf::from("/tmp/s.sock"));
    assert_eq!(
        parse(&["ping", "--socket", "/tmp/s.sock"]).unwrap().socket,
        want
    );
    assert_eq!(
        parse(&["list", "--socket=unix:/tmp/s.sock"])
            .unwrap()
            .socket,
        want
    );
    let call = parse(&["call", "node", "--socket", "/tmp/s.sock", "--depth", "1"]).unwrap();
    assert_eq!(call.socket, want);
    assert_eq!(
        call.verb,
        BotVerb::Call {
            tool: "node".into(),
            arguments: json!({"depth": 1})
        }
    );
    assert_eq!(parse(&["ping"]).unwrap().socket, None);
}

#[test]
fn a_non_local_socket_address_is_refused() {
    let err = parse(&["ping", "--socket", "http://example.com:4242"]).unwrap_err();
    assert!(err.contains("local Unix socket"), "{err}");
    assert!(err.contains("http://example.com:4242"), "{err}");
}

#[test]
fn http_is_refused_for_every_operation_even_among_call_arguments() {
    for args in [
        &["list", "--http", "http://127.0.0.1:4242"][..],
        &["ping", "--http=http://example.com"],
        &["call", "explore", "--http", "http://example.com"],
        &["rpc", "{}", "--http", "http://example.com"],
    ] {
        let err = parse(args).unwrap_err();
        assert!(
            err.starts_with("'--http' is not supported"),
            "{args:?}: {err}"
        );
    }
}

#[test]
fn usage_errors_are_reported() {
    for (args, part) in [
        (&[][..], "needs an operation"),
        (&["fetch"], "unknown botlink operation 'fetch'"),
        (&["ping", "extra"], "unexpected argument 'extra'"),
        (&["call"], "needs a tool name"),
        (&["call", "--limit"], "needs a tool name"),
        (&["call", "explore", "[1]"], "must be a JSON object"),
        (&["rpc", "{}", "{}"], "unexpected argument '{}'"),
        (&["rpc", "--frame"], "unexpected argument '--frame'"),
        (&["ping", "--socket"], "'--socket' needs a value"),
        (
            &["ping", "--socket", "/a", "--socket", "/b"],
            "'--socket' was given twice",
        ),
    ] {
        let err = parse(args).unwrap_err();
        assert!(err.contains(part), "{args:?}: {err}");
    }
}
