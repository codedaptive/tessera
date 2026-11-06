//! `Session::new`.

use super::Session;
use ::server_core::protocol::ToolRegistry;
use ::server_core::anchor::RepoAnchor;
use crate::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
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
