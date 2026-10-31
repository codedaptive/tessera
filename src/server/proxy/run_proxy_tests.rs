use super::test_out::{fallback, SharedOut};
use super::{run_proxy, DaemonRetry, ProxyLink};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Cursor, Write};
use std::os::unix::net::UnixStream;
use std::sync::mpsc::channel;
use std::sync::Mutex;
use std::time::Duration;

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
        let slot = Mutex::new(Some(proxy_end));
        let connect = move || slot.lock().unwrap().take();
        run_proxy(link, connect, None, BufReader::new(proxy_in))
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
    let running =
        std::thread::spawn(move || run_proxy(link, || None, None, BufReader::new(proxy_in)));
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
        let slot = Mutex::new(Some(proxy_end));
        let connect = move || slot.lock().unwrap().take();
        run_proxy(link, connect, None, BufReader::new(proxy_in))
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

/// A server on one end of a pair: answers every request with `{"from": tag}`, reports each method it sees,
/// and closes after `answers` replies.
fn fake_server(
    end: UnixStream,
    tag: &'static str,
    answers: usize,
    seen: std::sync::mpsc::Sender<Value>,
) {
    std::thread::spawn(move || {
        let mut writer = end.try_clone().unwrap();
        let mut left = answers;
        for line in BufReader::new(end).lines() {
            let message: Value = serde_json::from_str(&line.unwrap()).unwrap();
            let _ = seen.send(message["method"].clone());
            let reply = json!({"jsonrpc": "2.0", "id": message["id"], "result": {"from": tag}});
            writeln!(writer, "{reply}").unwrap();
            left -= 1;
            if left == 0 {
                return;
            }
        }
    });
}

#[test]
fn a_lost_server_is_tried_again_and_a_new_one_gets_the_clients_initialize() {
    let (first_proxy, first_server) = UnixStream::pair().unwrap();
    let (second_proxy, second_server) = UnixStream::pair().unwrap();
    let (first_seen, first_methods) = channel();
    let (second_seen, second_methods) = channel();
    // The first answers the forwarded initialize and one call, then goes away.
    fake_server(first_server, "first", 2, first_seen);
    fake_server(second_server, "second", 2, second_seen);
    let streams = Mutex::new(vec![second_proxy, first_proxy]);
    let connect = move || streams.lock().unwrap().pop();
    let retry = DaemonRetry {
        base: Duration::from_millis(20),
        max: Duration::from_millis(100),
    };
    let out = SharedOut::default();
    let link = ProxyLink::new(fallback(), Box::new(out.clone()));
    let (proxy_in, mut client_in) = std::io::pipe().unwrap();
    let running =
        std::thread::spawn(move || run_proxy(link, connect, Some(retry), BufReader::new(proxy_in)));
    let init = json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {}});
    let call = |id: u64| json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": "x"}});
    writeln!(client_in, "{init}\n{}", call(1)).unwrap();
    let wait = Duration::from_secs(5);
    assert_eq!(
        first_methods.recv_timeout(wait).unwrap(),
        json!("initialize")
    );
    assert_eq!(
        first_methods.recv_timeout(wait).unwrap(),
        json!("tools/call")
    );
    // The replacement is primed with the client's own initialize before anything else.
    assert_eq!(
        second_methods.recv_timeout(wait).unwrap(),
        json!("initialize")
    );
    writeln!(client_in, "{}", call(2)).unwrap();
    assert_eq!(
        second_methods.recv_timeout(wait).unwrap(),
        json!("tools/call")
    );
    let got = parsed(&out.wait_lines(3));
    drop(client_in);
    running.join().unwrap().unwrap();
    assert_eq!(got[1]["result"], json!({"from": "first"}));
    assert_eq!(got[2]["result"], json!({"from": "second"}));
    assert_eq!(got.len(), 3, "{got:?}");
}

#[test]
fn in_process_replies_keep_the_clients_order_every_time() {
    // The connect thread fails while the client is still writing: lines queued while connecting and lines
    // routed after the failure must be answered in the order they were sent.
    for round in 0..200 {
        let out = SharedOut::default();
        let link = ProxyLink::new(fallback(), Box::new(out.clone()));
        let (proxy_in, mut client_in) = std::io::pipe().unwrap();
        let running =
            std::thread::spawn(move || run_proxy(link, || None, None, BufReader::new(proxy_in)));
        for id in 1..=4 {
            writeln!(
                client_in,
                "{}",
                json!({"jsonrpc": "2.0", "id": id, "method": "ping"})
            )
            .unwrap();
        }
        // The client keeps its stdin open until it has its replies, as a host does.
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        while out.lines().len() < 4 && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_micros(100));
        }
        let replies = out.lines();
        drop(client_in);
        running.join().unwrap().unwrap();
        let ids: Vec<Value> = parsed(&replies).iter().map(|r| r["id"].clone()).collect();
        assert_eq!(
            ids,
            [json!(1), json!(2), json!(3), json!(4)],
            "round {round}"
        );
    }
}
