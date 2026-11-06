//! `Session::new`.

use super::{Session, ToolRegistry};
use crate::server::anchor::RepoAnchor;
use crate::server::engine::Engine;
use crate::server::projects::{open_fake_project, OpenProjects};
use std::sync::Arc;

impl Session {
    /// A session for `anchor` with `focus` serving the tools in `registry` from an engine of its own, whose
    /// projects are the stand-in `FakeProject` and never idle out (a session that should share or idle-close
    /// them is made with `Session::shared`). Its allowlist is the default (none: the default surface is
    /// listed); `with_allowlist` sets another.
    pub fn new(
        anchor: Option<RepoAnchor>,
        focus: &[String],
        registry: impl Into<Arc<ToolRegistry>>,
    ) -> Session {
        let projects = OpenProjects::new(open_fake_project(), None);
        Session::shared(anchor, focus, Arc::new(Engine::new(registry, projects)))
    }
}
