//! `Engine::with_builder`.

use super::Engine;
use crate::server::builder::ProjectBuilder;
use std::sync::Arc;

impl Engine {
    /// This engine, asking `builder` to `ensure` before each tool call runs. Releasing the roots its table lets
    /// go of is the table's own hook (`OpenProjects::with_release_hook`), and stopping the builder is left to
    /// whoever made the engine, after it has shut down.
    pub fn with_builder(self, builder: Arc<dyn ProjectBuilder>) -> Engine {
        Engine {
            builder: Some(builder),
            ..self
        }
    }
}
