//! `PinnedOpener::pass` (fork 4fdda779 pinned-open.ts:103-157).

use super::reason_of::reason_of;
use super::unopenable_reason::unopenable_reason;
use super::PinnedOpener;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::PoisonError;

impl PinnedOpener {
    /// One pass: open every pinned root that has an index and is not open and held, and return when it is done.
    /// Never fails: a root that cannot be opened is logged and the pass goes on. A call while a pass runs waits for
    /// THAT pass and returns without running another; after `stop` it returns at once.
    pub fn pass(&self) {
        if self.stopped.load(Ordering::SeqCst) {
            return;
        }
        let mut flight = self.flight.lock().unwrap_or_else(PoisonError::into_inner);
        if flight.running {
            let generation = flight.generation;
            flight.waiting += 1;
            while flight.running && flight.generation == generation {
                flight = self.done.wait(flight).unwrap_or_else(PoisonError::into_inner);
            }
            flight.waiting -= 1;
            return;
        }
        flight.running = true;
        drop(flight);
        let _end = PassEnd(self);
        self.run();
    }

    fn run(&self) {
        let roots = self.deps.list_pinned().unwrap_or_default();
        let pinned: HashSet<&PathBuf> = roots.iter().collect();
        let mut last_logged = self.last_logged.lock().unwrap_or_else(PoisonError::into_inner);
        last_logged.retain(|root, _| pinned.contains(root));
        // One root at a time: after a restart every pinned root is opened, and each open queues a hold and a
        // catch-up on the builder, which must not be flooded at once.
        for root in &roots {
            if self.stopped.load(Ordering::SeqCst) {
                return;
            }
            if self.deps.is_open(root) {
                last_logged.remove(root);
                continue;
            }
            if let Some(skip) = unopenable_reason(root) {
                self.note(&mut last_logged, root, format!("skipped: {skip}"));
                continue;
            }
            match self.deps.open(root) {
                Ok(()) => {
                    last_logged.remove(root);
                }
                Err(err) => self.note(&mut last_logged, root, format!("not opened: {}", reason_of(&err))),
            }
        }
    }

    /// Logs `[CodeGraph MCP] Pinned project <root> <what>` unless that exact `what` was the root's last.
    fn note(&self, last_logged: &mut HashMap<PathBuf, String>, root: &Path, what: String) {
        if last_logged.get(root) == Some(&what) {
            return;
        }
        self.deps.log(&format!("[CodeGraph MCP] Pinned project {} {what}", root.display()));
        last_logged.insert(root.to_path_buf(), what);
    }
}

/// Ends the running pass when dropped, whether it returned or unwound, as the fork's `.finally` clears `inFlight`
/// (pinned-open.ts:110): a pass that panics must not leave `running` set, or every later pass would wait forever.
struct PassEnd<'a>(&'a PinnedOpener);

impl Drop for PassEnd<'_> {
    fn drop(&mut self) {
        let mut flight = self.0.flight.lock().unwrap_or_else(PoisonError::into_inner);
        flight.running = false;
        flight.generation += 1;
        self.0.done.notify_all();
    }
}
