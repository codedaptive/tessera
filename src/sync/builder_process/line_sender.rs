//! `line_sender`: the builder service's `send`, as lines on the process's stdout.

use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use super::process_event::ProcessEvent;
use crate::sync::BuilderToServer;

/// The service's sends written to `output`, one JSON line each (`BuilderToServer::to_line`), flushed at once so the
/// server reads every message when it is sent. The lock keeps lines from the service's threads whole. A write that
/// fails is the server gone (the fork's failed `send`): it sends `Closed` to `events` once, and every later message is
/// dropped unwritten.
pub(super) fn line_sender<W: Write + Send + 'static>(
    output: W,
    events: Sender<ProcessEvent>,
) -> Arc<dyn Fn(&BuilderToServer) + Send + Sync> {
    let output = Mutex::new(output);
    let events = Mutex::new(events);
    let broken = AtomicBool::new(false);
    Arc::new(move |message: &BuilderToServer| {
        if broken.load(Ordering::SeqCst) {
            return;
        }
        let mut output = output.lock().unwrap_or_else(|e| e.into_inner());
        let written = output.write_all(message.to_line().as_bytes()).and_then(|()| output.flush());
        if written.is_err() && !broken.swap(true, Ordering::SeqCst) {
            let _ = events.lock().unwrap_or_else(|e| e.into_inner()).send(ProcessEvent::Closed);
        }
    })
}
