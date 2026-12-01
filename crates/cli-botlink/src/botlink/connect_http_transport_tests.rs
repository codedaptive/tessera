use super::test_daemon::start;
use super::{botlink_command, connect_http_transport, BotHttp, LocalHttpUrl};
use ::cli_support::ServeEnv;
use ::shared::test_repo::TempDir;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread::JoinHandle;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn names(reply: &Value) -> Vec<&str> {
    reply["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect()
}

fn at(host: &str, port: u16, path: &str) -> BotHttp {
    BotHttp::Url(LocalHttpUrl {
        host: host.into(),
        port,
        path: path.into(),
    })
}

/// A fake MCP HTTP server on a free port of 127.0.0.1. It answers every request 200 with the session id `s-1`:
/// a POST with the result `{"tools": [], "content": []}` for the frame's id, a DELETE with no body; with
/// `json_initialize` false, the `initialize` POST (the one without a session id) gets the body `not json`
/// instead. It records each request's method and `Mcp-Session-Id` until a `STOP` request, and returns the record.
fn fake_server(json_initialize: bool) -> (u16, JoinHandle<Vec<(String, Option<String>)>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = std::thread::spawn(move || {
        let mut seen = Vec::new();
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            let method = line.split(' ').next().unwrap().to_string();
            if method == "STOP" {
                break;
            }
            let (mut session, mut length) = (None, 0);
            loop {
                let mut field = String::new();
                reader.read_line(&mut field).unwrap();
                let Some((name, value)) = field.trim_end().split_once(':') else {
                    break;
                };
                if name.eq_ignore_ascii_case("Mcp-Session-Id") {
                    session = Some(value.trim().to_string());
                } else if name.eq_ignore_ascii_case("Content-Length") {
                    length = value.trim().parse().unwrap();
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let reply = match method.as_str() {
                "DELETE" => String::new(),
                _ if !json_initialize && session.is_none() => "not json".to_string(),
                _ => {
                    let frame: Value = serde_json::from_slice(&body).unwrap();
                    json!({"jsonrpc": "2.0", "id": frame["id"], "result": {"tools": [], "content": []}}).to_string()
                }
            };
            write!(stream, "HTTP/1.1 200 OK\r\nMcp-Session-Id: s-1\r\nContent-Length: {}\r\n\r\n{reply}", reply.len())
                .unwrap();
            seen.push((method, session));
        }
        seen
    });
    (port, server)
}

mod integration {
    use super::*;

    #[test]
    fn zit_a_session_on_the_recorded_port_or_a_given_url_answers_and_ends_after_the_last_frame() {
        let _measurements = ::repo_state::measurement_test_lock();
        let tmp = TempDir::new("bot-http-connect");
        let daemon = start(&tmp.path, VERSION);
        let port = daemon.http_port.expect("the test server serves HTTP");
        let recorded = ServeEnv {
            state_dir: Some(tmp.path.display().to_string()),
            tools: Some("node".into()),
            ..ServeEnv::default()
        };
        let list = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}).to_string();
        let notification = json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string();
        for (target, env, endpoint, tools) in [
            (BotHttp::Recorded, recorded, format!("http://127.0.0.1:{port}/mcp"), vec!["codegraph_node"]),
            (
                at("localhost", port, "/mcp"),
                ServeEnv::default(),
                format!("http://localhost:{port}/mcp"),
                vec!["codegraph_explore"],
            ),
        ] {
            let mut transport = connect_http_transport(&target, &env, &tmp.path).unwrap();
            assert_eq!(transport.kind, "http");
            assert_eq!(transport.endpoint.as_deref(), Some(endpoint.as_str()));
            assert_eq!(transport.build.as_deref(), Some(VERSION));
            let reply = (transport.send)(&list, false).unwrap().unwrap();
            assert_eq!(names(&reply), tools, "{endpoint}");
            assert_eq!((transport.send)(&notification, true), Ok(None), "{endpoint}");
            let ended = (transport.send)(&list, true).unwrap_err();
            assert_eq!(ended, format!("the Tessera server on {endpoint} answered HTTP status 404"));
        }
        daemon.stop();
    }

    #[test]
    fn zit_no_record_no_server_or_a_wrong_path_is_a_failure() {
        let _measurements = ::repo_state::measurement_test_lock();
        let tmp = TempDir::new("bot-http-fail");
        let empty = tmp.path.join("empty-state");
        std::fs::create_dir_all(&empty).unwrap();
        let missing = tmp.path.join("missing-state");
        let daemon = start(&tmp.path.join("state"), VERSION);
        let port = daemon.http_port.expect("the test server serves HTTP");
        let closed = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let in_state = |dir: &std::path::Path| ServeEnv {
            state_dir: Some(dir.display().to_string()),
            ..ServeEnv::default()
        };
        for (target, env, want) in [
            (
                BotHttp::Recorded,
                in_state(&empty),
                format!("no Tessera server has recorded an HTTP port in {}", empty.join("http-port").display()),
            ),
            (
                BotHttp::Recorded,
                in_state(&missing),
                format!("no Tessera server has recorded an HTTP port in {}", missing.display()),
            ),
            (
                at("127.0.0.1", closed, "/mcp"),
                ServeEnv::default(),
                format!("no Tessera server answered on http://127.0.0.1:{closed}/mcp"),
            ),
            (
                at("127.0.0.1", port, "/"),
                ServeEnv::default(),
                format!("the Tessera server on http://127.0.0.1:{port}/ answered HTTP status 404"),
            ),
        ] {
            let err = connect_http_transport(&target, &env, &tmp.path).err().unwrap();
            assert!(err.starts_with(&want), "{err}");
        }
        daemon.stop();
    }

    #[test]
    fn zit_every_operation_ends_its_session_with_one_delete() {
        let tmp = TempDir::new("bot-http-delete");
        let issued = Some("s-1".to_string());
        for args in [
            vec!["ping"],
            vec!["list"],
            vec!["call", "explore"],
            vec!["rpc", r#"{"jsonrpc":"2.0","id":3,"method":"ping"}"#],
        ] {
            let (port, server) = fake_server(true);
            let url = format!("http://127.0.0.1:{port}/mcp");
            let mut all: Vec<String> = args.iter().map(|s| s.to_string()).collect();
            all.extend(["--http".to_string(), url]);
            let code = botlink_command(
                &all,
                &ServeEnv::default(),
                Some(&tmp.path),
                &mut std::io::empty(),
                &mut Vec::<u8>::new(),
            );
            assert_eq!(code, 0, "{args:?}");
            TcpStream::connect(("127.0.0.1", port))
                .unwrap()
                .write_all(b"STOP / HTTP/1.1\r\n\r\n")
                .unwrap();
            assert_eq!(
                server.join().unwrap(),
                vec![
                    ("POST".to_string(), None),
                    ("POST".to_string(), issued.clone()),
                    ("DELETE".to_string(), issued.clone()),
                ],
                "{args:?}"
            );
        }
    }

    #[test]
    fn zit_a_connect_that_fails_after_the_session_id_ends_that_session() {
        let tmp = TempDir::new("bot-http-bad-init");
        let (port, server) = fake_server(false);
        let err = connect_http_transport(&at("127.0.0.1", port, "/mcp"), &ServeEnv::default(), &tmp.path)
            .err()
            .unwrap();
        assert_eq!(err, format!("the Tessera server's reply on http://127.0.0.1:{port}/mcp is not JSON"));
        TcpStream::connect(("127.0.0.1", port))
            .unwrap()
            .write_all(b"STOP / HTTP/1.1\r\n\r\n")
            .unwrap();
        assert_eq!(
            server.join().unwrap(),
            vec![("POST".to_string(), None), ("DELETE".to_string(), Some("s-1".to_string()))]
        );
    }
}
