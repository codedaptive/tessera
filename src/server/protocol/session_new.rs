//! `Session::new`.

use super::{Session, ToolRegistry};
use crate::server::allowlist::ToolAllowlist;
use crate::server::anchor::RepoAnchor;
use crate::server::focus::session_focus_entries;
use std::sync::Arc;

impl Session {
    /// A session for `anchor` with `focus` (the `--focus` values; kept as `session_focus_entries` reads them:
    /// normalised, deduplicated, empty when one is `.`) serving the tools in `registry`, which may be the one
    /// registry every session of a server shares (`Arc<ToolRegistry>`) or a registry of its own. Its
    /// allowlist is the default (none: the default surface is listed); `with_allowlist` sets another.
    pub fn new(
        anchor: Option<RepoAnchor>,
        focus: &[String],
        registry: impl Into<Arc<ToolRegistry>>,
    ) -> Session {
        Session {
            anchor,
            focus: session_focus_entries(focus),
            allowlist: ToolAllowlist::default(),
            registry: registry.into(),
        }
    }
}
