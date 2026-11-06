use super::botlink_command;
use super::test_daemon::start;
use ::cli_support::ServeEnv;
use ::server_core::anchor::MISSING_PROJECT_PATH_TEXT;
use ::shared::test_repo::init_repo;
use ::shared::test_repo::TempDir;
use serde_json::{json, Value};
use std::io::Cursor;
use std::path::Path;

/// Runs the command with `args` and `stdin`; the exit code and stdout, which must be one JSON line or empty.
fn bot(args: &[&str], launch_dir: Option<&Path>, stdin: &str) -> (i32, Option<Value>) {
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let mut out = Vec::new();
    let mut input = Cursor::new(stdin.as_bytes().to_vec());
    let env = ServeEnv::default();
    let code = botlink_command(&args, &env, launch_dir, &mut input, &mut out);
    let text = String::from_utf8(out).unwrap();
    if text.is_empty() {
        return (code, None);
    }
    assert_eq!(text.matches('\n').count(), 1, "{text}");
    (code, Some(serde_json::from_str(text.trim_end()).unwrap()))
}

#[test]
fn usage_errors_exit_64_with_ok_false() {
    let (code, out) = bot(&["fetch"], None, "");
    assert_eq!(code, 64);
    let out = out.unwrap();
    assert_eq!(out["ok"], json!(false));
    assert!(out["error"]
        .as_str()
        .unwrap()
        .contains("unknown botlink operation"));
    let (code, out) = bot(&["rpc", "[1]"], None, "");
    assert_eq!(code, 64);
    assert_eq!(
        out.unwrap()["error"],
        json!("the rpc frame is not a JSON object")
    );
}

#[test]
fn a_non_local_address_exits_64_and_nothing_connects() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    for args in [
        &["ping", "--socket", url.as_str()][..],
        &["list", "--http", url.as_str()],
    ] {
        let (code, out) = bot(args, Some(Path::new("/")), "");
        assert_eq!(code, 64, "{args:?}");
        assert_eq!(out.unwrap()["ok"], json!(false));
    }
    let accepted = listener.accept();
    assert!(accepted.is_err(), "nothing may connect");
}

#[test]
fn no_working_directory_or_no_server_exits_1() {
    let (code, out) = bot(&["ping"], None, "");
    assert_eq!(
        (code, out.unwrap()["error"].clone()),
        (1, json!("cannot read the working directory"))
    );
    let tmp = TempDir::new("bot-cmd-none");
    let socket = tmp.path.join("nothing.sock");
    let (code, out) = bot(
        &["ping", "--socket", socket.to_str().unwrap()],
        Some(&tmp.path),
        "",
    );
    assert_eq!(code, 1);
    assert_eq!(out.unwrap()["ok"], json!(false));
}

#[test]
fn the_operations_against_a_server() {
    let _measurements = ::repo_state::measurement_test_lock();
    let tmp = TempDir::new("bot-cmd-ops");
    let repo = init_repo(&tmp.path.join("repo"));
    let daemon = start(&tmp.path.join("state"), env!("CARGO_PKG_VERSION"));
    let socket = daemon.socket_path.to_str().unwrap().to_string();
    let run = |args: &[&str], stdin: &str| {
        let mut all = args.to_vec();
        all.extend(["--socket", socket.as_str()]);
        bot(&all, Some(&repo), stdin)
    };

    let (code, out) = run(&["ping"], "");
    assert_eq!(code, 0);
    assert_eq!(
        out.unwrap(),
        json!({"ok": true, "transport": "socket", "endpoint": socket, "toolCount": 1, "build": env!("CARGO_PKG_VERSION")})
    );

    let (code, out) = run(&["list"], "");
    assert_eq!(code, 0);
    assert_eq!(out.unwrap()["tools"][0]["name"], json!("codegraph_explore"));

    let (code, out) = run(
        &[
            "call",
            "explore",
            r#"{"projectPath":"src","depth":{"n":1}}"#,
        ],
        "",
    );
    assert_eq!(code, 0);
    let text = out.unwrap()["content"][0]["text"]
        .as_str()
        .unwrap()
        .to_string();
    let echoed: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(echoed["projectPath"], json!(repo.join("src")));
    assert_eq!(echoed["args"]["depth"], json!({"n": 1}));

    let (code, out) = run(&["call", "explore"], "");
    assert_eq!(code, 0);
    assert_eq!(
        out.unwrap(),
        json!({"content": [{"type": "text", "text": MISSING_PROJECT_PATH_TEXT}]})
    );

    let (code, out) = run(
        &["call", "node", "--projectPath", repo.to_str().unwrap()],
        "",
    );
    assert_eq!((code, out.unwrap()["isError"].clone()), (2, json!(true)));

    let (code, out) = run(&["call", "nope", "--projectPath", "."], "");
    assert_eq!(code, 1);
    assert!(out.unwrap()["error"]
        .as_str()
        .unwrap()
        .contains("Unknown tool: codegraph_nope"));

    let (code, out) = run(&["rpc", r#"{"jsonrpc":"2.0","id":7,"method":"ping"}"#], "");
    assert_eq!(
        (code, out),
        (0, Some(json!({"jsonrpc": "2.0", "id": 7, "result": {}})))
    );

    let (code, out) = run(
        &["rpc"],
        "{\n\"jsonrpc\": \"2.0\", \"id\": \"s\", \"method\": \"tools/list\"\n}\n",
    );
    assert_eq!(code, 0);
    assert_eq!(out.unwrap()["id"], json!("s"));

    let (code, out) = run(
        &[
            "rpc",
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        ],
        "",
    );
    assert_eq!((code, out), (0, None));

    let (code, out) = run(
        &["rpc", r#"{"jsonrpc":"2.0","id":8,"method":"no/such"}"#],
        "",
    );
    assert_eq!(code, 1);
    assert_eq!(out.unwrap()["error"]["code"], json!(-32601));
    daemon.stop();
}
