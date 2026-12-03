//! `Session::shared`.

use super::Session;
use ::server_core::allowlist::ToolAllowlist;
use ::server_core::anchor::RepoAnchor;
use crate::engine::Engine;
use ::server_core::focus::session_focus_entries;
use std::sync::Arc;

impl Session {
    /// A session for `anchor` with `focus` (the `--focus` values; kept as `session_focus_entries` reads them:
    /// normalised, deduplicated, empty when one is `.`) served from `engine`, which other sessions may share.
    /// Its opaque tool-state slot starts empty and belongs only to this session, not the shared engine.
    /// Its allowlist is the default (none: the default surface is listed); `with_allowlist` sets another.
    /// It is not a control session, so `codegraph/indexWrite`, `codegraph/cliToolCall` and `codegraph/cliCommand`
    /// are refused; `with_control_client` makes it one.
    pub fn shared(anchor: Option<RepoAnchor>, focus: &[String], engine: Arc<Engine>) -> Session {
        Session {
            anchor,
            focus: session_focus_entries(focus),
            allowlist: ToolAllowlist::default(),
            control_client: false,
            session_state: std::sync::Mutex::new(None),
            engine,
        }
    }
}
