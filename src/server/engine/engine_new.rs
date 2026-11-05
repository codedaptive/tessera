//! `Engine::new`.

use super::Engine;
use crate::server::maintenance::LastCall;
use crate::server::projects::OpenProjects;
use crate::server::protocol::ToolRegistry;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

impl Engine {
    /// An engine serving the tools in `registry` with the open-project table `projects`, and no builder
    /// (`with_builder` gives it one).
    pub fn new(registry: impl Into<Arc<ToolRegistry>>, projects: OpenProjects) -> Engine {
        Engine {
            registry: registry.into(),
            projects: Arc::new(projects),
            last_call: Arc::new(LastCall::new(
                u64::try_from(
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis(),
                )
                .unwrap_or(u64::MAX),
            )),
            builder: None,
            builder_guidance: Mutex::new(Default::default()),
        }
    }
}
