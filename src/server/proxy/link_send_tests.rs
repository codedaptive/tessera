use super::{link_send, LinkState, LinkStatus};
use serde_json::json;
use std::io::{BufRead, BufReader};
use std::os::unix::net::UnixStream;

#[test]
fn writes_the_line_and_remembers_requests_but_not_initialize_or_notifications() {
    let (ours, theirs) = UnixStream::pair().unwrap();
    let mut state = LinkState {
        status: LinkStatus::Ready(ours),
        pending: vec![],
        init_id: None,
        inflight: vec![],
    };
    for message in [
        json!({"jsonrpc": "2.0", "id": 0, "method": "initialize"}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        json!({"jsonrpc": "2.0", "id": 5, "method": "tools/call"}),
    ] {
        link_send(&mut state, message.to_string());
    }
    assert_eq!(state.inflight.len(), 1);
    assert_eq!(state.inflight[0].0, json!(5));
    let mut reader = BufReader::new(theirs);
    let mut first = String::new();
    reader.read_line(&mut first).unwrap();
    assert!(first.contains("initialize"), "{first}");
}
