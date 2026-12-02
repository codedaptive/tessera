use super::test_daemon::start;
use super::{recorded_http_url, LocalHttpUrl};
use ::cli_support::ServeEnv;
use ::shared::test_repo::TempDir;

const VERSION: &str = env!("CARGO_PKG_VERSION");

// Every case has a server of this or a newer version answering, or fails before the search: a start would run
// `current_exe()`, which here is the test harness.
#[test]
fn the_recorded_port_of_the_reached_server_is_the_url_or_the_reason_is_the_error() {
    let _measurements = ::repo_state::measurement_test_lock();
    let tmp = TempDir::new("bot-recorded-url");
    let in_state = |dir: &std::path::Path| ServeEnv {
        state_dir: Some(dir.display().to_string()),
        ..ServeEnv::default()
    };

    let ours = tmp.path.join("ours");
    let daemon = start(&ours, VERSION);
    let port = daemon.http_port.expect("the test server serves HTTP");
    assert_eq!(
        recorded_http_url(&in_state(&ours), &tmp.path),
        Ok(LocalHttpUrl {
            host: "127.0.0.1".to_string(),
            port,
            path: "/mcp".to_string(),
        })
    );
    daemon.stop();

    let newer = tmp.path.join("newer");
    let daemon = start(&newer, "999999.0.0");
    assert_eq!(
        recorded_http_url(&in_state(&newer), &tmp.path),
        Err(format!(
            "cannot reach or start the CodeGraph server: a server of version 999999.0.0 answers on {}, and this \
             is version {VERSION}.",
            daemon.socket_path.display()
        ))
    );
    daemon.stop();

    let relative = ServeEnv {
        state_dir: Some("relative/state".into()),
        ..ServeEnv::default()
    };
    let err = recorded_http_url(&relative, &tmp.path).unwrap_err();
    assert!(
        err.starts_with(r#"CODEGRAPH_STATE_DIR must be an absolute path (it is "relative/state")"#),
        "{err}"
    );
}
