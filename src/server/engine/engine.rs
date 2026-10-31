//! The state one server shares between its sessions.

use crate::server::projects::OpenProjects;
use crate::server::protocol::ToolRegistry;
use std::sync::Arc;

/// The heavyweight, shared part of a server (the fork's `MCPEngine`): the tool registry and the open-project
/// table. The machine server makes one and every connection's session serves from it; a direct session has one
/// of its own. A session keeps only what is its client's: its anchor, focus and allowlist.
pub struct Engine {
    pub registry: Arc<ToolRegistry>,
    pub projects: Arc<OpenProjects>,
}
