//! A running machine server.

use super::{ClientEntry, ServerLock};
use crate::server::engine::Engine;
use crate::server::maintenance::MaintenanceTimer;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// The machine server of one state dir (spec item 1), started with `Daemon::start`: it holds the lock, listens
/// on its socket, and serves every connection with a session of its own over one shared `engine`, so every
/// client on the machine is served by one process and one open-project table. It never stops for being idle;
/// `stop` ends it (the detached server process calls it on SIGTERM or SIGINT).
pub struct Daemon {
    /// The socket it listens on (the first usable candidate).
    pub socket_path: PathBuf,
    /// Its lock file, holding `lock`.
    pub pid_file: PathBuf,
    /// The record it published in the lock file.
    pub lock: ServerLock,
    /// What its sessions share: the tools and the open projects.
    pub engine: Arc<Engine>,
    pub(super) stopping: Arc<AtomicBool>,
    /// Present only with a builder; stopped before clients and the engine.
    pub(super) maintenance: Option<MaintenanceTimer>,
    /// The connections being served, by number, with each client's hello once read, so `stop` and the
    /// dead-client sweep can close them.
    pub(super) clients: Arc<Mutex<HashMap<u64, ClientEntry>>>,
    /// The accept loop and the idle closer, joined by `stop`.
    pub(super) threads: Mutex<Vec<JoinHandle<()>>>,
}
