use ::cli_support::test_out::SharedOut;
use super::serve_through_server;
use ::cli_support::ServeEnv;
use ::cli_support::ServeMode;
use ::server_core::protocol::ToolRegistry;
use std::io::Cursor;

#[test]
fn a_relative_state_dir_is_reported_and_the_session_served_directly() {
    let _measurements = ::repo_state::measurement_test_lock();
    let env = ServeEnv {
        mode: ServeMode::Proxy,
        state_dir: Some("relative/state".into()),
        ppid_poll: Some("0".into()),
        ..ServeEnv::default()
    };
    let out = SharedOut::default();
    let mut errors = Vec::new();
    let input = Cursor::new("{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n");
    serve_through_server(
        &std::env::temp_dir(),
        &[],
        ToolRegistry::new(),
        &env,
        input,
        out.clone(),
        &mut errors,
    )
    .unwrap();
    let errors = String::from_utf8(errors).unwrap();
    assert!(
        errors.starts_with("[CodeGraph MCP] CODEGRAPH_STATE_DIR must be an absolute path"),
        "{errors}"
    );
    assert!(
        errors.ends_with("Serving this session in-process.\n"),
        "{errors}"
    );
    assert_eq!(out.text(), "{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n");
}
