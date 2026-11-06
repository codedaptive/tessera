use super::serve_connection;
use crate::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;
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
