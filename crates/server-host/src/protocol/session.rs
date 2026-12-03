//! One MCP client's session.

use ::server_core::allowlist::ToolAllowlist;
use ::server_core::anchor::RepoAnchor;
use crate::engine::Engine;
use std::any::Any;
use std::sync::{Arc, Mutex};

/// One MCP client's view of the server: its launch repo anchor, focus, tool allowlist, whether it is the CLI's
/// control connection, and opaque tool state, plus the engine it is served from. It holds no project: every
/// tool call names its `projectPath`, and the handshake opens nothing. The engine (tools, open projects) is
/// behind an `Arc`, so several sessions can serve from one.
pub struct Session {
    /// The repository the session answers for; None when the client reported no launch directory, in which
    /// case every tool call is answered with guidance to restart the session.
    pub(super) anchor: Option<RepoAnchor>,
    /// Normalised repo-relative focus entries (`server::focus::session_focus_entries`), empty for none.
    pub(super) focus: Vec<String>,
    /// What `tools/list` shows this session and which tools it may call.
    pub(super) allowlist: ToolAllowlist,
    /// True on the codegraph CLI's control connection (its hello's `control: 1` and no `launchDir`), the only
    /// session `codegraph/indexWrite`, `codegraph/cliToolCall` and `codegraph/cliCommand` are answered on.
    pub(super) control_client: bool,
    /// Tools own the stored type; the session owns its lifetime, independently of the shared engine.
    pub(super) session_state: Mutex<Option<Box<dyn Any + Send + Sync>>>,
    pub(super) engine: Arc<Engine>,
}
