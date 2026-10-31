use super::test_out::{fallback, SharedOut};
use super::ProxyLink;
use serde_json::json;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;

#[test]
fn sends_what_waited_relays_replies_and_drops_the_initialize_reply() {
    let out = SharedOut::default();
    let link = ProxyLink::new(fallback(), Box::new(out.clone()));
    link.state.lock().unwrap().init_id = Some(json!(0));
    link.route(json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call"}).to_string());
    let (ours, theirs) = UnixStream::pair().unwrap();
    link.attach(ours);
    let mut reader = BufReader::new(theirs.try_clone().unwrap());
    let mut sent = String::new();
    reader.read_line(&mut sent).unwrap();
    assert!(sent.contains("\"id\":4"), "{sent}");
    let mut server = theirs;
    writeln!(
        server,
        "{}",
        json!({"jsonrpc": "2.0", "id": 0, "result": {}})
    )
    .unwrap();
    writeln!(
        server,
        "{}",
        json!({"jsonrpc": "2.0", "id": 4, "result": {"ok": true}})
    )
    .unwrap();
    let got = out.wait_lines(1);
    assert_eq!(
        got,
        ["{\"jsonrpc\":\"2.0\",\"id\":4,\"result\":{\"ok\":true}}"]
    );
    assert!(link.state.lock().unwrap().inflight.is_empty());
    link.close();
}
