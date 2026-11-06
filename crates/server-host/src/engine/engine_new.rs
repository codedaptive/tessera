//! `Engine::new`.

use super::Engine;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;
use std::sync::{Arc, Mutex};

impl Engine {
    /// An engine serving the tools in `registry` with the open-project table `projects`, and no builder
    /// (`with_builder` gives it one).
    pub fn new(registry: impl Into<Arc<ToolRegistry>>, projects: OpenProjects) -> Engine {
        Engine {
            registry: registry.into(),
            projects: Arc::new(projects),
            builder: None,
            builder_guidance: Mutex::new(Default::default()),
        }
    }
}
