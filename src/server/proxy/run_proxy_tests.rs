use super::test_out::{fallback, SharedOut};
use super::{run_proxy, ProxyLink};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Cursor, Write};
use std::os::unix::net::UnixStream;

fn lines(items: &[Value]) -> Cursor<String> {
    Cursor::new(items.iter().map(|v| format!("{v}\n")).collect())
}

fn parsed(out: &[String]) -> Vec<Value> {
    out.iter()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

#[test]
fn the_handshake_is_local_calls_go_to_the_server_and_its_initialize_reply_is_dropped() {
    let (proxy_end, server_end) = UnixStream::pair().unwrap();
    let server = std::thread::spawn(move || {
        let mut writer = server_end.try_clone().unwrap();
        let mut seen = Vec::new();
        for line in BufReader::new(server_end).lines() {
            let message: Value = serde_json::from_str(&line.unwrap()).unwrap();
            seen.push(message["method"].clone());
            writeln!(
                writer,
                "{}",
                json!({"jsonrpc": "2.0", "id": message["id"], "result": {"from": "server"}})
            )
            .unwrap();
        }
        seen
    });
    let out = SharedOut::default();
    let link = ProxyLink::new(fallback(), Box::new(out.clone()));
    let input = lines(&[
        json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {}}),
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "server/discover"}),
        json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "x"}}),
    ]);
    // The client keeps its stdin open until its call is answered; a Cursor would end at once.
    let (proxy_in, mut client_in) = std::io::pipe().unwrap();
    let running = std::thread::spawn(move || {
        run_proxy(link, move || Some(proxy_end), BufReader::new(proxy_in))
    });
    client_in.write_all(input.get_ref().as_bytes()).unwrap();
    let got = parsed(&out.wait_lines(4));
    drop(client_in);
    running.join().unwrap().unwrap();
    assert_eq!(got[0]["result"]["serverInfo"]["name"], json!("codegraph"));
    assert_eq!(got[1]["result"]["tools"], json!([]));
    assert_eq!(got[2]["error"]["code"], json!(-32601));
    assert_eq!(
        got[3],
        json!({"jsonrpc": "2.0", "id": 3, "result": {"from": "server"}})
    );
    assert_eq!(got.len(), 4, "{got:?}");
    assert_eq!(
        server.join().unwrap(),
        [json!("initialize"), json!("tools/call")]
    );
}

#[test]
fn with_no_server_calls_are_served_in_process() {
    let out = SharedOut::default();
    let link = ProxyLink::new(fallback(), Box::new(out.clone()));
    let (proxy_in, mut client_in) = std::io::pipe().unwrap();
    let running = std::thread::spawn(move || run_proxy(link, || None, BufReader::new(proxy_in)));
    for line in [
        json!({"jsonrpc": "2.0", "id": 1, "method": "ping"}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "codegraph_explore"}}),
        json!({"jsonrpc": "2.0", "id": 3, "method": "codegraph/releaseProject", "params": {"root": "/r"}}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
    ] {
        writeln!(client_in, "{line}").unwrap();
    }
    let got = parsed(&out.wait_lines(3));
    drop(client_in);
    running.join().unwrap().unwrap();
    assert_eq!(got[0], json!({"jsonrpc": "2.0", "id": 1, "result": {}}));
    assert_eq!(
        got[1]["error"]["message"],
        json!("Unknown tool: codegraph_explore")
    );
    assert_eq!(
        got[2]["error"],
        json!({"code": -32603, "message": "CodeGraph daemon unavailable"})
    );
    assert_eq!(got.len(), 3);
}

#[test]
fn a_server_lost_mid_call_has_the_call_re_served_in_process() {
    let (proxy_end, server_end) = UnixStream::pair().unwrap();
    let out = SharedOut::default();
    let link = ProxyLink::new(fallback(), Box::new(out.clone()));
    let (proxy_in, mut client_in) = std::io::pipe().unwrap();
    let running = std::thread::spawn(move || {
        run_proxy(link, move || Some(proxy_end), BufReader::new(proxy_in))
    });
    writeln!(
        client_in,
        "{}",
        json!({"jsonrpc": "2.0", "id": 9, "method": "ping"})
    )
    .unwrap();
    // The server reads the call and dies without answering.
    let mut seen = String::new();
    BufReader::new(server_end.try_clone().unwrap())
        .read_line(&mut seen)
        .unwrap();
    assert!(seen.contains("\"id\":9"), "{seen}");
    drop(server_end);
    let got = parsed(&out.wait_lines(1));
    drop(client_in);
    running.join().unwrap().unwrap();
    assert_eq!(got, [json!({"jsonrpc": "2.0", "id": 9, "result": {}})]);
}
