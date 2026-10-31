use super::test_out::{fallback, SharedOut};
use super::{LinkStatus, ProxyLink};
use serde_json::json;

#[test]
fn serves_what_waited_once_and_a_second_failure_does_nothing() {
    let out = SharedOut::default();
    let link = ProxyLink::new(fallback(), Box::new(out.clone()));
    link.route(json!({"jsonrpc": "2.0", "id": 1, "method": "ping"}).to_string());
    link.state.lock().unwrap().inflight.push((
        json!(2),
        json!({"jsonrpc": "2.0", "id": 2, "method": "ping"}).to_string(),
    ));
    link.fail("test");
    assert!(matches!(
        link.state.lock().unwrap().status,
        LinkStatus::Failed
    ));
    assert_eq!(out.wait_lines(2).len(), 2);
    link.fail("again");
    link.close();
    assert_eq!(out.lines().len(), 2);
}
