//! `BuilderFreshSync`: the engine's builder lent to a tool as its `FreshSync` handle.

use super::ProjectBuilder;

/// A `FreshSync` that asks the engine's `ProjectBuilder` to sync a root, borrowed for one tool call.
pub struct BuilderFreshSync<'a> {
    pub(super) builder: &'a dyn ProjectBuilder,
}
