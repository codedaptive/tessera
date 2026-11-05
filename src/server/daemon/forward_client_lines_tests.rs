use super::forward_client_lines::forward_client_lines;
use crate::server::maintenance::{LastCall, MaintenanceClock};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

// A hang guard, not a timing budget: server threads may be delayed under load.
const HANG_GUARD: Duration = Duration::from_secs(60);

#[test]
fn unread_queued_line_is_stamped_on_arrival() {
    let (mut client, server) = UnixStream::pair().unwrap();
    let last = Arc::new(LastCall::new(1));
    let now = Arc::new(AtomicU64::new(10));
    let (tick, ticks) = mpsc::channel();
    let clock: MaintenanceClock = {
        let now = now.clone();
        Arc::new(move || { let value = now.load(Ordering::SeqCst); tick.send(value).unwrap(); value })
    };
    let (lines, reader) = forward_client_lines(BufReader::new(server), last.clone(), clock);
    client.write_all(b"A\n").unwrap();
    let (read, received) = mpsc::channel();
    std::thread::spawn(move || {
        let mut lines = lines;
        let mut first = Vec::new();
        lines.read_until(b'\n', &mut first).unwrap();
        assert!(read.send((first, lines)).is_ok());
    });
    let (first, mut lines) = received.recv_timeout(HANG_GUARD).unwrap();
    assert_eq!(first, b"A\n");
    assert_eq!(last.at(), 10);
    assert_eq!(ticks.recv_timeout(HANG_GUARD).unwrap(), 10);
    now.store(20, Ordering::SeqCst);
    client.write_all(b"B\n").unwrap();
    assert_eq!(ticks.recv_timeout(HANG_GUARD).unwrap(), 20);
    let deadline = Instant::now() + HANG_GUARD;
    while last.at() < 20 && Instant::now() < deadline { std::thread::yield_now(); }
    assert_eq!(last.at(), 20, "B must be stamped before the consumer reads it");
    let (read, received) = mpsc::channel();
    std::thread::spawn(move || {
        let mut second = Vec::new();
        lines.read_until(b'\n', &mut second).unwrap();
        read.send(second).unwrap();
    });
    assert_eq!(received.recv_timeout(HANG_GUARD).unwrap(), b"B\n");
    client.shutdown(std::net::Shutdown::Write).unwrap();
    let (joined, done) = mpsc::channel();
    std::thread::spawn(move || { reader.join().unwrap(); joined.send(()).unwrap(); });
    done.recv_timeout(HANG_GUARD).unwrap();
}
