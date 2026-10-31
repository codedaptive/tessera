use super::ServerPaths;
use crate::server::test_repo::TempDir;

#[test]
fn the_state_dir_socket_comes_first_then_the_tmp_fallback_keyed_on_identity() {
    let tmp = TempDir::new("paths");
    let p = ServerPaths::for_state_dir(&tmp.path).unwrap();
    assert_eq!(p.pid_file, tmp.join("server.pid"));
    assert_eq!(p.log_file, tmp.join("server.log"));
    assert_eq!(p.sockets[0], tmp.join("server.sock"));
    let fallback = p.sockets[1].file_name().unwrap().to_str().unwrap();
    assert!(fallback.starts_with("codegraph-server-") && fallback.ends_with(".sock"));
    assert_eq!(fallback.len(), "codegraph-server-.sock".len() + 16);
    // Another spelling of the same directory reaches the same fallback socket.
    std::fs::create_dir(tmp.join("x")).unwrap();
    let again = ServerPaths::for_state_dir(&tmp.join("x/..")).unwrap();
    assert_eq!(again.sockets[1], p.sockets[1]);
    assert_eq!(again.state_id, p.state_id);
}

#[test]
fn a_long_state_dir_uses_the_fallback_alone_and_a_missing_one_has_no_paths() {
    let tmp = TempDir::new("paths-long");
    let long = tmp.join(&"d".repeat(90));
    std::fs::create_dir_all(&long).unwrap();
    let p = ServerPaths::for_state_dir(&long).unwrap();
    assert_eq!(p.sockets.len(), 1);
    assert!(p.sockets[0].starts_with(std::env::temp_dir()));
    assert_eq!(ServerPaths::for_state_dir(&tmp.join("missing")), None);
}
