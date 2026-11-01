use super::local_socket_address;
use std::path::PathBuf;

#[test]
fn an_absolute_path_or_a_unix_url_names_a_local_socket() {
    assert_eq!(
        local_socket_address("/tmp/state/server.sock"),
        Some(PathBuf::from("/tmp/state/server.sock"))
    );
    assert_eq!(
        local_socket_address("unix:/tmp/state/server.sock"),
        Some(PathBuf::from("/tmp/state/server.sock"))
    );
}

#[test]
fn a_network_address_or_a_relative_path_is_refused() {
    for raw in [
        "http://example.com",
        "http://example.com:4242",
        "http://127.0.0.1:4242",
        "https://localhost/",
        "tcp://10.0.0.1:4242",
        "10.0.0.1:4242",
        "localhost:4242",
        "[::1]:4242",
        "server.sock",
        "unix:server.sock",
        "unix:",
        "",
        "/tmp/a\0b",
    ] {
        assert_eq!(local_socket_address(raw), None, "{raw:?}");
    }
}
