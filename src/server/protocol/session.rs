//! One MCP client's session.

use crate::server::allowlist::ToolAllowlist;
use crate::server::anchor::RepoAnchor;
use crate::server::engine::Engine;
use std::sync::Arc;

/// One MCP client's view of the server: the repo anchor of its launch directory, its focus, its tool allowlist
/// and the engine it is served from. It holds no project: every tool call names its `projectPath`, and the
/// handshake opens nothing. The engine (tools, open projects) is behind an `Arc`, so several sessions can serve
/// from one.
pub struct Session {
    /// The repository the session answers for; None when the client reported no launch directory, in which
    /// case every tool call is answered with guidance to restart the session.
    pub(super) anchor: Option<RepoAnchor>,
    /// Normalised repo-relative focus entries (`server::focus::session_focus_entries`), empty for none.
    pub(super) focus: Vec<String>,
    /// What `tools/list` shows this session and which tools it may call.
    pub(super) allowlist: ToolAllowlist,
    pub(super) engine: Arc<Engine>,
}
