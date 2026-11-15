//! `BuilderFreshSync`: the engine's builder lent to a tool as its `FreshSync` handle.

use super::ProjectBuilder;
use std::sync::Arc;

/// A `FreshSync` that asks the engine's `ProjectBuilder` to sync a root. It holds its own reference to the
/// builder, so a sync it starts on another thread can outlive the tool call that asked for it.
pub struct BuilderFreshSync {
    pub(super) builder: Arc<dyn ProjectBuilder>,
}
