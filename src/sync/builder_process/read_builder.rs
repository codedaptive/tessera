//! `read_builder`: a builder child's messages and its exit.

use std::io::{BufRead, BufReader};
use std::process::{Child, ChildStdout};
use std::sync::Arc;
use std::time::Instant;

use super::apply_message::apply_message;
use super::builder_exited::builder_exited;
use super::client_shared::ClientShared;
use super::ensure_with::ensure_with;
use super::resend_asks::resend_asks;
use crate::sync::BuilderToServer;

/// The reader thread of the child of `generation`: each stdout line that is a `BuilderToServer` message goes into
/// the state while this is still the current child (`apply_message`); other lines are not the protocol and are
/// skipped. On `ready` every held root and build is asked for again, each `ensure` on a thread of its own (its
/// reply comes through this thread). When stdout ends the child is waited for and its exit handled
/// (`builder_exited`), which schedules the next builder.
pub(super) fn read_builder(shared: Arc<ClientShared>, mut child: Child, stdout: ChildStdout, generation: u64) {
    for line in BufReader::new(stdout).split(b'\n') {
        let Ok(line) = line else { break };
        let Ok(message) = serde_json::from_slice::<BuilderToServer>(line.trim_ascii()) else { continue };
        let mut state = shared.lock();
        if state.child.as_ref().map(|child| child.generation) != Some(generation) {
            continue;
        }
        let asks = if apply_message(&mut state, message) { resend_asks(&mut state) } else { Vec::new() };
        drop(state);
        shared.notify();
        for ask in asks {
            let resending = shared.clone();
            let resend = move || {
                ensure_with(&resending, &ask.project_path, ask.anchor_root.as_deref());
            };
            if let Err(e) = std::thread::Builder::new().name("tessera-builder-resend".into()).spawn(resend) {
                shared.log(&format!("could not send a root to the new index builder: {e}"));
            }
        }
    }
    let status = child.wait();
    let pid = child.id();
    let mut state = shared.lock();
    let stopping = state.stopping;
    let exited = builder_exited(&mut state, generation, Instant::now(), &shared.options.timings);
    drop(state);
    shared.notify();
    if exited && !stopping {
        let how = status.map_or_else(|e| format!("unknown: {e}"), |status| status.to_string());
        shared.log(&format!("index builder (pid {pid}) exited ({how}); restarting"));
    }
}
