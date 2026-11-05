use super::forward_client_lines::forward_client_lines;
use crate::server::maintenance::{LastCall, MaintenanceClock};
use std::io::{self, BufReader, Cursor, Read, Write};
use std::os::unix::net::UnixStream;
use std::sync::{mpsc, Arc};
use std::time::Duration;

// A hang guard, not a timing budget: server threads may be delayed under load.
const HANG_GUARD: Duration = Duration::from_secs(60);

#[test]
fn put_back_non_utf8_and_final_unterminated_line_pass_through() {
    let (mut client, server) = UnixStream::pair().unwrap();
    client.write_all(b"\xff\nlast\xfe").unwrap();
    client.shutdown(std::net::Shutdown::Write).unwrap();
    let input = BufReader::new(Cursor::new(b"put-back\n".to_vec()).chain(BufReader::new(server)));
    let clock: MaintenanceClock = Arc::new(|| 42);
    let last = Arc::new(LastCall::new(0));
    let (mut lines, reader) = forward_client_lines(input, last.clone(), clock);
    let (read, received) = mpsc::channel();
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        lines.read_to_end(&mut bytes).unwrap();
        read.send(bytes).unwrap();
    });
    assert_eq!(received.recv_timeout(HANG_GUARD).unwrap(), b"put-back\n\xff\nlast\xfe");
    assert_eq!(last.at(), 42);
    let (joined, done) = mpsc::channel();
    std::thread::spawn(move || { reader.join().unwrap(); joined.send(()).unwrap(); });
    done.recv_timeout(HANG_GUARD).unwrap();
}

#[test]
fn shutdown_wakes_blocked_producer_and_consumer() {
    let (client, server) = UnixStream::pair().unwrap();
    let (mut lines, reader) = forward_client_lines(
        BufReader::new(server), Arc::new(LastCall::new(0)), Arc::new(|| 1),
    );
    let (ready, started) = mpsc::channel();
    let (finished, done) = mpsc::channel();
    std::thread::spawn(move || {
        ready.send(()).unwrap();
        let mut bytes = Vec::new();
        finished.send(lines.read_to_end(&mut bytes).map(|_| bytes)).unwrap();
    });
    started.recv_timeout(HANG_GUARD).unwrap();
    client.shutdown(std::net::Shutdown::Both).unwrap();
    assert!(done.recv_timeout(HANG_GUARD).unwrap().unwrap().is_empty());
    let (joined, reader_done) = mpsc::channel();
    std::thread::spawn(move || { reader.join().unwrap(); joined.send(()).unwrap(); });
    reader_done.recv_timeout(HANG_GUARD).unwrap();
}

struct FailingRead;
impl Read for FailingRead {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::new(io::ErrorKind::InvalidData, "broken input"))
    }
}

#[test]
fn read_error_is_forwarded_to_the_consumer() {
    let (mut lines, reader) = forward_client_lines(
        BufReader::new(FailingRead), Arc::new(LastCall::new(0)), Arc::new(|| 1),
    );
    let (read, received) = mpsc::channel();
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        read.send(lines.read_to_end(&mut bytes).unwrap_err().kind()).unwrap();
    });
    assert_eq!(received.recv_timeout(HANG_GUARD).unwrap(), io::ErrorKind::InvalidData);
    let (joined, done) = mpsc::channel();
    std::thread::spawn(move || { reader.join().unwrap(); joined.send(()).unwrap(); });
    done.recv_timeout(HANG_GUARD).unwrap();
}
