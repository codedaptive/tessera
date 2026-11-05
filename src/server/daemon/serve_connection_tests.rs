use super::serve_connection;
use crate::server::engine::Engine;
use crate::server::projects::{open_fake_project, OpenProjects};
use crate::server::protocol::ToolRegistry;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::sync::Arc;

fn start() -> (
    UnixStream,
    BufReader<UnixStream>,
    std::thread::JoinHandle<std::io::Result<()>>,
) {
    let (client, server) = UnixStream::pair().unwrap();
    let engine = Arc::new(Engine::new(
        ToolRegistry::new(),
        OpenProjects::new(open_fake_project(), None),
    ));
    let served = std::thread::spawn(move || {
        serve_connection(server, engine, "{\"hello\":1}", None, &|_| {})
    });
    let reader = BufReader::new(client.try_clone().unwrap());
    (client, reader, served)
}

fn line(reader: &mut BufReader<UnixStream>) -> String {
    let mut text = String::new();
    reader.read_line(&mut text).unwrap();
    text
}

#[test]
fn client_hello_alone_updates_last_call_before_any_request() {
    let mut engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
    engine.last_call = Arc::new(crate::server::maintenance::LastCall::new(0));
    let last = engine.last_call.clone();
    let before_connect = u64::try_from(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis()).unwrap();
    let (mut client, server) = UnixStream::pair().unwrap();
    client.set_read_timeout(Some(std::time::Duration::from_secs(2))).unwrap();
    let served = std::thread::spawn(move || serve_connection(server, Arc::new(engine), "{\"hello\":1}", None, &|_| {}));
    let mut reader = BufReader::new(client.try_clone().unwrap());
    assert_eq!(line(&mut reader), "{\"hello\":1}\n");
    writeln!(client, "{}", json!({"codegraph_client": 1, "pid": 1})).unwrap();
    client.shutdown(std::net::Shutdown::Write).unwrap();
    served.join().unwrap().unwrap();
    assert!(last.at() >= before_connect, "hello was not stamped: {} < {before_connect}", last.at());
}

#[test]
fn request_line_updates_the_shared_last_call() {
    let (mut client, server) = UnixStream::pair().unwrap();
    client.set_read_timeout(Some(std::time::Duration::from_secs(2))).unwrap();
    let engine = Arc::new(Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None)));
    let last = engine.last_call.clone();
    let initial = last.at();
    let served = std::thread::spawn(move || serve_connection(server, engine, "{\"hello\":1}", None, &|_| {}));
    let mut reader = BufReader::new(client.try_clone().unwrap());
    line(&mut reader);
    let before_send = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
    writeln!(client, "{}", json!({"jsonrpc": "2.0", "id": 8, "method": "ping"})).unwrap();
    let reply: Value = serde_json::from_str(&line(&mut reader)).unwrap();
    assert_eq!(reply["id"], json!(8));
    assert!(last.at() >= initial);
    assert!(last.at() >= before_send);
    client.shutdown(std::net::Shutdown::Write).unwrap();
    served.join().unwrap().unwrap();
}

#[test]
fn sends_the_hello_first_then_serves_after_a_client_hello() {
    let (mut client, mut reader, served) = start();
    assert_eq!(line(&mut reader), "{\"hello\":1}\n");
    writeln!(client, "{}", json!({"codegraph_client": 1, "pid": 1})).unwrap();
    writeln!(
        client,
        "{}",
        json!({"jsonrpc": "2.0", "id": 7, "method": "ping"})
    )
    .unwrap();
    let reply: Value = serde_json::from_str(&line(&mut reader)).unwrap();
    assert_eq!(reply, json!({"jsonrpc": "2.0", "id": 7, "result": {}}));
    client.shutdown(std::net::Shutdown::Write).unwrap();
    served.join().unwrap().unwrap();
}

#[test]
fn a_client_without_a_hello_has_its_first_message_answered() {
    let (mut client, mut reader, served) = start();
    line(&mut reader);
    writeln!(
        client,
        "{}",
        json!({"jsonrpc": "2.0", "id": 8, "method": "ping"})
    )
    .unwrap();
    let reply: Value = serde_json::from_str(&line(&mut reader)).unwrap();
    assert_eq!(reply["id"], json!(8));
    client.shutdown(std::net::Shutdown::Write).unwrap();
    served.join().unwrap().unwrap();
}
