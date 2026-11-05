//! Reads a connection's client lines on a thread of their own, so each is stamped as activity when it arrives.

use super::client_lines::ClientLines;
use crate::server::maintenance::{LastCall, MaintenanceClock};
use std::io::BufRead;
use std::sync::mpsc::{self, Sender};
use std::sync::Arc;
use std::thread::JoinHandle;

/// Starts a thread that reads `input` line by line, touches `last_call` with `clock()` as each line arrives, and
/// hands the line's raw bytes to the returned `ClientLines`. The session reads, handles and answers one line before
/// it reads the next, so stamping here rather than in the session counts a line the client sends while a call runs.
/// Bytes pass unchanged (not UTF-8 included), and a final line without a newline is forwarded. A read error is
/// handed on and ends the thread; so do the end of `input` and a dropped `ClientLines`.
///
/// The channel is unbounded on purpose: a bounded one would block this thread when the session falls behind, and a
/// blocked reader stops stamping. The client is a local process of the same user, so it can only queue what it sends.
pub(super) fn forward_client_lines<R: BufRead + Send + 'static>(
    input: R,
    last_call: Arc<LastCall>,
    clock: MaintenanceClock,
) -> (ClientLines, JoinHandle<()>) {
    let (sender, lines) = mpsc::channel();
    let reader = std::thread::spawn(move || forward(input, &last_call, &clock, &sender));
    let client_lines = ClientLines {
        lines,
        chunk: Vec::new(),
        consumed: 0,
    };
    (client_lines, reader)
}

/// The reader thread's loop: one `read_until` per line, stamped before it is sent so the stamp never lags the line.
fn forward(
    mut input: impl BufRead,
    last_call: &LastCall,
    clock: &MaintenanceClock,
    lines: &Sender<std::io::Result<Vec<u8>>>,
) {
    loop {
        let mut line = Vec::new();
        match input.read_until(b'\n', &mut line) {
            Ok(0) => return,
            Ok(_) => {
                last_call.touch(clock());
                if lines.send(Ok(line)).is_err() {
                    return;
                }
            }
            Err(error) => {
                // The consumer may already be gone; the thread ends either way.
                let _ = lines.send(Err(error));
                return;
            }
        }
    }
}
