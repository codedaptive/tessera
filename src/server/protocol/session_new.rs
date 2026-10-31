//! `Session::new`.

use super::{Session, ToolRegistry};
use crate::server::anchor::RepoAnchor;
use crate::server::focus::session_focus_entries;

impl Session {
    /// A session for `anchor` with `focus` (the `--focus` values; kept as `session_focus_entries` reads them:
    /// normalised, deduplicated, empty when one is `.`) serving the tools in `registry`.
    pub fn new(anchor: Option<RepoAnchor>, focus: &[String], registry: ToolRegistry) -> Session {
        Session {
            anchor,
            focus: session_focus_entries(focus),
            registry,
        }
    }
}
