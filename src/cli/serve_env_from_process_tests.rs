use super::{ServeEnv, ServeMode};

fn env(vars: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let vars: Vec<(String, String)> = vars
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    move |name| vars.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone())
}

#[test]
fn the_proxy_unless_this_is_the_server_or_the_server_is_opted_out() {
    assert_eq!(ServeEnv::from_process(&env(&[]), 5).mode, ServeMode::Proxy);
    let internal = env(&[
        ("CODEGRAPH_DAEMON_INTERNAL", "1"),
        ("CODEGRAPH_NO_DAEMON", "1"),
    ]);
    assert_eq!(ServeEnv::from_process(&internal, 5).mode, ServeMode::Server);
    assert_eq!(
        ServeEnv::from_process(&env(&[("CODEGRAPH_NO_DAEMON", "yes")]), 5).mode,
        ServeMode::Direct
    );
    for off in ["", "0", "FALSE"] {
        let e = env(&[
            ("CODEGRAPH_NO_DAEMON", off),
            ("CODEGRAPH_DAEMON_INTERNAL", off),
        ]);
        assert_eq!(
            ServeEnv::from_process(&e, 5).mode,
            ServeMode::Proxy,
            "{off:?}"
        );
    }
}

#[test]
fn reads_each_variable_and_keeps_the_parent_pid() {
    let e = env(&[
        ("CODEGRAPH_MCP_TOOLS", "node"),
        ("CODEGRAPH_PROJECT_IDLE_TIMEOUT_MS", "100"),
        ("CODEGRAPH_STATE_DIR", "/s"),
        ("HOME", "/h"),
        ("CODEGRAPH_HOST_PPID", "9"),
        ("CODEGRAPH_PPID_POLL_MS", "0"),
    ]);
    let got = ServeEnv::from_process(&e, 77);
    assert_eq!(got.tools.as_deref(), Some("node"));
    assert_eq!(got.project_idle.as_deref(), Some("100"));
    assert_eq!(got.state_dir.as_deref(), Some("/s"));
    assert_eq!(got.home, Some("/h".into()));
    assert_eq!(got.host_ppid.as_deref(), Some("9"));
    assert_eq!(got.ppid_poll.as_deref(), Some("0"));
    assert_eq!(got.parent_pid, 77);
}
