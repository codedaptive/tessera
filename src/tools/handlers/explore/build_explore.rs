//! Public constructed-state controller: callers without a trusted session listing get safe explore-only hints.
use crate::tools::{project::IndexedProject, explore::session::ExploreProjectState};
use serde_json::{Map, Value};
use super::{rendering::ExploreAnswer, build_explore_with_capabilities::build_explore_with_capabilities};

/// Builds text and delivery proof without mutating history. `prior` is the trusted bounded view for this project.
/// Session adapters use the crate-private capability entry; this public entry never infers a listing from args.
pub fn build_explore(project: &IndexedProject, raw_query: &str, args: &Map<String, Value>, prior: Option<&ExploreProjectState>) -> Result<ExploreAnswer, String> {
    build_explore_with_capabilities(project, raw_query, args, prior, false)
}
