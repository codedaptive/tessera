//! `BuilderLease`: the builder's Kit drain lease and in-process queue guard.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{mpsc::Sender, Mutex};
use std::thread::JoinHandle;

/// Keeps a queue registered until its heartbeat thread has released the Kit lease and stopped.
pub(super) struct BuilderLease {
    pub(super) key: PathBuf,
    pub(super) held: &'static Mutex<HashSet<PathBuf>>,
    pub(super) stop: Option<Sender<()>>,
    pub(super) thread: Option<JoinHandle<()>>,
}
