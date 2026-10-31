//! What every connection of one server shares.

use crate::server::engine::Engine;
use std::collections::HashMap;
use std::os::unix::net::UnixStream;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

/// The accept loop's state (`accept_connections`): the shared engine, the server hello every connection gets,
/// this process's `CODEGRAPH_MCP_TOOLS` for clients whose hello names none, the stop flag, and the
/// connections being served.
pub struct Accepting {
    pub engine: Arc<Engine>,
    pub hello_line: String,
    pub process_tools: Option<String>,
    pub stopping: Arc<AtomicBool>,
    pub clients: Arc<Mutex<HashMap<u64, UnixStream>>>,
}
