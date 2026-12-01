//! What every HTTP connection of one machine server shares.

use super::HttpSessions;
use crate::engine::Engine;
use std::sync::Arc;

/// The state each HTTP connection's requests are answered from: the server's engine (tools, open projects,
/// client activity), this process's `CODEGRAPH_MCP_TOOLS` for sessions whose `initialize` carried no
/// `Codegraph-Tools`, the live sessions by `Mcp-Session-Id`, and the server's pid, sent on every response as
/// `Codegraph-Server-Pid` so `<program> daemon` can tell this server from another program on the port.
pub struct HttpShared {
    pub engine: Arc<Engine>,
    pub process_tools: Option<String>,
    pub sessions: HttpSessions,
    pub server_pid: u32,
}
