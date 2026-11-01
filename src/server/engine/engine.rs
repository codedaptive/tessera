//! The state one server shares between its sessions.

use crate::server::builder::ProjectBuilder;
use crate::server::projects::OpenProjects;
use crate::server::protocol::ToolRegistry;
use std::sync::Arc;

/// The heavyweight, shared part of a server (the fork's `MCPEngine`): the tool registry, the open-project
/// table, and the index builder when it has one. The machine server makes one and every connection's session
/// serves from it; a direct session has one of its own. A session keeps only what is its client's: its anchor,
/// focus and allowlist.
pub struct Engine {
    pub registry: Arc<ToolRegistry>,
    pub projects: Arc<OpenProjects>,
    /// Asked to `ensure` before each tool call runs (`Engine::with_builder`); None: no builder, every call is
    /// answered from whatever index exists.
    pub builder: Option<Arc<dyn ProjectBuilder>>,
}
