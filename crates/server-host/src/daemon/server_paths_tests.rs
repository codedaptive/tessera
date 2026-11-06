use super::ServerPaths;

#[test]
fn paths_compare_by_value() {
    let p = ServerPaths {
        state_dir: "/s".into(),
        state_id: "1:2".into(),
        pid_file: "/s/server.pid".into(),
        log_file: "/s/server.log".into(),
        sockets: vec!["/s/server.sock".into()],
    };
    assert_eq!(p.clone(), p);
}
