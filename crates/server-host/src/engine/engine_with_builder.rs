//! `Engine::with_builder`.

use super::Engine;
use crate::builder::ProjectBuilder;
use std::sync::Arc;

impl Engine {
    /// This engine, asking `builder` to `ensure` when the call's index is not already open and held, or may
    /// need a seed or rebuild. Releasing roots and catching a stale layer up before each open of a root the table
    /// does not hold are the table's hooks (`OpenProjects::with_release_hook_in`, `with_open_hook`);
    /// stopping is left to whoever made the engine, after it has shut down.
    pub fn with_builder(self, builder: Arc<dyn ProjectBuilder>) -> Engine {
        Engine {
            builder: Some(builder),
            ..self
        }
    }
}
