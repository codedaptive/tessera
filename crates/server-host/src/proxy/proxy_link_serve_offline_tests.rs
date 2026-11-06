use super::test_out::{fallback, SharedOut};
use super::ProxyLink;
use serde_json::{json, Value};

#[test]
fn answers_calls_and_pings_refuses_other_requests_and_ignores_the_rest() {
    let out = SharedOut::default();
    let link = ProxyLink::new(fallback(), Box::new(out.clone()));
    for message in [
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {}}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "ping"}),
        json!({"jsonrpc": "2.0", "id": 3, "method": "tools/list"}),
        json!({"jsonrpc": "2.0", "id": 4, "method": "initialize"}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
    ] {
        link.serve_offline(&message.to_string());
    }
    link.serve_offline("{oops");
    let got: Vec<Value> = out
        .lines()
        .iter()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(got.len(), 3);
    assert_eq!(got[0]["error"]["message"], json!("Missing tool name"));
    assert_eq!(got[1]["result"], json!({}));
    assert_eq!(
        got[2]["error"]["message"],
        json!("CodeGraph daemon unavailable")
    );
}
