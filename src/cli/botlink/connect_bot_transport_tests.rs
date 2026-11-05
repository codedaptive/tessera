use super::connect_bot_transport;
use super::test_daemon::start;
use crate::cli::ServeEnv;
use crate::shared::test_repo::TempDir;
use serde_json::{json, Value};
use crate::shared::PROGRAM_NAME;

#[test]
fn executable_hints_use_program_name_when_automatic_botlink_connection_fails() {
    let _measurements = crate::sync::measurement_test_lock();
    let tmp = TempDir::new("bot-connect-newer-hint");
    // A newer server refuses automatic replacement immediately, without starting a detached process.
    let daemon = start(&tmp.path, "999999.0.0");
    let env = ServeEnv {
        state_dir: Some(tmp.path.display().to_string()),
        ..ServeEnv::default()
    };
    let err = connect_bot_transport(None, &env, &tmp.path)
        .err()
        .expect("a newer server must not accept this release's connection");
    daemon.stop();
    assert_eq!(
        err,
        format!(
            "no Tessera server of version {VERSION} answered for {} and none could be started \
             (a server of another version may hold it; see `{PROGRAM_NAME} daemon`)",
            tmp.path.display()
        )
    );
}

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn list_frame() -> String {
    json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}).to_string()
}

fn names(reply: &Value) -> Vec<&str> {
    reply["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect()
}

#[test]
fn the_state_dirs_server_is_found_and_its_session_takes_this_processs_allowlist() {
    let _measurements = crate::sync::measurement_test_lock();
    let tmp = TempDir::new("bot-connect-state");
    let daemon = start(&tmp.path, VERSION);
    let env = ServeEnv {
        state_dir: Some(tmp.path.display().to_string()),
        tools: Some("node".into()),
        ..ServeEnv::default()
    };
    let mut transport = connect_bot_transport(None, &env, &tmp.path).unwrap();
    assert_eq!(transport.kind, "socket");
    assert_eq!(transport.build.as_deref(), Some(VERSION));
    let socket = daemon.socket_path.display().to_string();
    assert_eq!(transport.endpoint.as_deref(), Some(socket.as_str()));
    let reply = (transport.send)(&list_frame(), true).unwrap().unwrap();
    assert_eq!(names(&reply), vec!["codegraph_node"]);
    daemon.stop();
}

#[test]
fn a_named_socket_is_used_without_the_state_dir() {
    let _measurements = crate::sync::measurement_test_lock();
    let tmp = TempDir::new("bot-connect-socket");
    let daemon = start(&tmp.path, VERSION);
    let env = ServeEnv {
        state_dir: Some("relative/never/used".into()),
        ..ServeEnv::default()
    };
    let mut transport = connect_bot_transport(Some(&daemon.socket_path), &env, &tmp.path).unwrap();
    let reply = (transport.send)(&list_frame(), true).unwrap().unwrap();
    assert_eq!(names(&reply), vec!["codegraph_explore"]);
    daemon.stop();
}

#[test]
fn a_silent_socket_another_version_or_a_bad_state_dir_is_a_failure() {
    let _measurements = crate::sync::measurement_test_lock();
    let tmp = TempDir::new("bot-connect-fail");
    let env = ServeEnv::default();
    let nothing = tmp.path.join("nothing.sock");
    let err = connect_bot_transport(Some(&nothing), &env, &tmp.path)
        .err()
        .unwrap();
    assert!(err.starts_with("no Tessera server answered on"), "{err}");

    let daemon = start(&tmp.path, "0.0.0-other");
    let err = connect_bot_transport(Some(&daemon.socket_path), &env, &tmp.path)
        .err()
        .unwrap();
    assert!(err.contains("runs version 0.0.0-other"), "{err}");
    daemon.stop();

    let relative = ServeEnv {
        state_dir: Some("relative/state".into()),
        ..ServeEnv::default()
    };
    let err = connect_bot_transport(None, &relative, &tmp.path)
        .err()
        .unwrap();
    assert!(
        err.starts_with("CODEGRAPH_STATE_DIR must be an absolute path"),
        "{err}"
    );
}
