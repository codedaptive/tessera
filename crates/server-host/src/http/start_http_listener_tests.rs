mod integration {
    use super::super::start_http_listener;
    use super::super::test_shared::test_shared;
    use ::shared::test_repo::TempDir;
    use std::net::TcpListener;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;

    #[test]
    fn zit_a_port_that_cannot_be_recorded_or_bound_is_logged_and_gives_no_listener() {
        let tmp = TempDir::new("http-listener-off");
        let held = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = held.local_addr().unwrap().port();
        let held_file = tmp.path.join("held-port");
        std::fs::write(&held_file, port.to_string()).unwrap();
        let bad_file = tmp.path.join("bad-port");
        std::fs::write(&bad_file, "port").unwrap();
        for (file, named) in [(&held_file, format!("127.0.0.1:{port}")), (&bad_file, bad_file.display().to_string())] {
            let mut log = Vec::new();
            let engine = test_shared().engine;
            let listener = start_http_listener(file, engine, None, Arc::new(AtomicBool::new(false)), &mut log);
            assert!(listener.is_none(), "{named}");
            let log = String::from_utf8(log).unwrap();
            assert_eq!(log.lines().count(), 1, "{log}");
            assert!(log.contains(&named), "{log}");
        }
    }
}
