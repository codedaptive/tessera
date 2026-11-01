//! `read_lines`: the builder process's stdin, as events.

use std::io::{BufRead, BufReader, Read};
use std::sync::mpsc::Sender;

use super::process_event::ProcessEvent;

/// Reads `input` to its end, sending each line (its newline dropped, bytes that are not UTF-8 replaced) as a
/// `Line`, then one `Closed` when the input ends or a read fails. A last line without a newline is still a line.
/// Returns early, sending nothing more, once the receiver is gone.
pub(super) fn read_lines<R: Read>(input: R, events: &Sender<ProcessEvent>) {
    let mut reader = BufReader::new(input);
    let mut buffer = Vec::new();
    loop {
        buffer.clear();
        match reader.read_until(b'\n', &mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(_) => {
                if buffer.last() == Some(&b'\n') {
                    buffer.pop();
                }
                let line = String::from_utf8_lossy(&buffer).into_owned();
                if events.send(ProcessEvent::Line(line)).is_err() {
                    return;
                }
            }
        }
    }
    let _ = events.send(ProcessEvent::Closed);
}
