//! One MCP client's session.

use super::ToolRegistry;
use crate::server::anchor::RepoAnchor;

/// One MCP client's view of the server: the repo anchor of its launch directory, its focus, and the tools it
/// is served. It holds no project: every tool call names its `projectPath`, and the handshake opens nothing.
pub struct Session {
    /// The repository the session answers for; None when the client reported no launch directory, in which
    /// case every tool call is answered with guidance to restart the session.
    pub(super) anchor: Option<RepoAnchor>,
    /// Normalised repo-relative focus entries (`server::focus::session_focus_entries`), empty for none.
    pub(super) focus: Vec<String>,
    pub(super) registry: ToolRegistry,
}
