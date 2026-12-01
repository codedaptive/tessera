//! Real loopback TCP, one connection per row: `serve_http_connection` takes a `TcpStream`.

use super::test_shared::test_shared;
use super::{find_header, read_http_response, serve_http_connection};
use crate::maintenance::LastCall;
use std::io::{BufReader, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

// A hang guard, not a timing budget.
const HANG_GUARD: Duration = Duration::from_secs(60);

mod integration {
    use super::*;

    #[test]
    fn zit_requests_are_answered_in_turn_until_close_and_each_stamps_activity() {
        let get = "GET /mcp HTTP/1.1\r\nHost: localhost\r\n\r\n";
        let close = "DELETE /mcp HTTP/1.1\r\nHost: localhost\r\nConnection: keep-alive, Close\r\n\r\n";
        let pipelined = format!("{get}{close}");
        // Each row: what the client sends before shutting its side, the (status, Connection) of each response,
        // and whether `engine.last_call` was stamped.
        for (sent, expected, stamped) in [
            (pipelined.as_str(), vec![(405, None), (400, Some("close"))], true),
            ("BROKEN\r\n\r\n", vec![(400, Some("close"))], false),
            ("POST /mcp HTTP/1.1\r\nHost: localhost\r\n\r\n", vec![(411, Some("close"))], false),
            ("", vec![], false),
        ] {
            let mut shared = test_shared();
            let mut engine = Arc::try_unwrap(shared.engine).ok().unwrap();
            engine.last_call = Arc::new(LastCall::new(0));
            shared.engine = Arc::new(engine);
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
            client.set_read_timeout(Some(HANG_GUARD)).unwrap();
            let (stream, _) = listener.accept().unwrap();
            let server = std::thread::spawn(move || {
                let served = serve_http_connection(stream, &shared);
                (served, shared.engine.last_call.at())
            });
            client.write_all(sent.as_bytes()).unwrap();
            client.shutdown(Shutdown::Write).unwrap();
            let mut reader = BufReader::new(client);
            let mut answered = Vec::new();
            for _ in &expected {
                let response = read_http_response(&mut reader).unwrap();
                assert_eq!(find_header(&response.headers, "Codegraph-Server-Pid"), Some("4242"), "{sent:?}");
                answered.push((response.status, find_header(&response.headers, "Connection").map(String::from)));
            }
            let expected: Vec<_> = expected.into_iter().map(|(s, c)| (s, c.map(String::from))).collect();
            assert_eq!(answered, expected, "{sent:?}");
            assert_eq!(reader.read(&mut [0]).unwrap(), 0, "the server closed after the last response: {sent:?}");
            let (served, last_call) = server.join().unwrap();
            served.unwrap();
            assert_eq!(last_call > 0, stamped, "{sent:?}");
        }
    }
}
