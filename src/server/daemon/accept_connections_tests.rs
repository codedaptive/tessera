use super::daemon_start_tests::engine;
use super::{accept_connections, Accepting};
use crate::shared::test_repo::TempDir;
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

#[test]
fn serves_each_connection_and_ends_on_the_stop_flag() {
    let tmp = TempDir::new("accept");
    let path = tmp.join("s.sock");
    let listener = UnixListener::bind(&path).unwrap();
    let stopping = Arc::new(AtomicBool::new(false));
    let shared = Accepting {
        engine: Arc::new(engine()),
        hello_line: "{\"hi\":1}".into(),
        process_tools: None,
        stopping: stopping.clone(),
        clients: Arc::new(Mutex::new(HashMap::new())),
    };
    let accepting = std::thread::spawn(move || accept_connections(listener, shared));
    for _ in 0..2 {
        let mut line = String::new();
        BufReader::new(UnixStream::connect(&path).unwrap())
            .read_line(&mut line)
            .unwrap();
        assert_eq!(line, "{\"hi\":1}\n");
    }
    stopping.store(true, Ordering::SeqCst);
    let _ = UnixStream::connect(&path);
    accepting.join().unwrap();
}
