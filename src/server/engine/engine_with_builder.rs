//! `Engine::with_builder`.

use super::Engine;
use crate::server::builder::ProjectBuilder;
use std::sync::Arc;

impl Engine {
    /// This engine, asking `builder` to `ensure` when the call's index is not already open and held, or may
    /// need a seed or rebuild. Releasing roots is the table's hook (`OpenProjects::with_release_hook`);
    /// stopping is left to whoever made the engine, after it has shut down.
    pub fn with_builder(self, builder: Arc<dyn ProjectBuilder>) -> Engine {
        Engine {
            builder: Some(builder),
            ..self
        }
    }
}
