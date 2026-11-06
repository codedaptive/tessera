use super::test_out::{fallback, SharedOut};
use super::{LinkStatus, ProxyLink};
use serde_json::json;

#[test]
fn keeps_lines_while_connecting_and_serves_them_in_process_once_failed() {
    let out = SharedOut::default();
    let link = ProxyLink::new(fallback(), Box::new(out.clone()));
    let ping = json!({"jsonrpc": "2.0", "id": 1, "method": "ping"}).to_string();
    link.route(ping.clone());
    assert_eq!(link.state.lock().unwrap().pending, [ping.clone()]);
    assert!(out.lines().is_empty());
    link.state.lock().unwrap().status = LinkStatus::Failed;
    link.route(ping);
    assert_eq!(
        out.wait_lines(1),
        ["{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}"]
    );
}
