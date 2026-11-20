//! `RouteWalk`: the state of one walk over a file's routes tables (fork frameworks/vue-router.ts:138-142).
//! A type-only unit: its methods live in `route_walk_visit.rs` and `route_walk_visit_children.rs`, each with its own
//! sibling test, so this file has none (S-9, S-198).

use super::vue_route_entry::VueRouteEntry;
use std::collections::HashSet;

/// The comment-blanked source being walked, the routes found so far, and the `<path> <name>` keys already emitted,
/// so a route declared twice is emitted once.
pub(super) struct RouteWalk<'s> {
    pub(super) safe: &'s str,
    pub(super) out: Vec<VueRouteEntry>,
    pub(super) seen: HashSet<String>,
}
