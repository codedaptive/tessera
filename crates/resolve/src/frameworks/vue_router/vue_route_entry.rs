//! `VueRouteEntry`: one route a routes table declares (fork frameworks/vue-router.ts:75-87).
//! A type-only unit: it has no function of its own, so no sibling test (S-9, S-198).

use super::vue_layout::VueLayout;

/// A route: its full `path` (a child's joined onto its parents'), the `name` `router.push({ name })` uses, the
/// `component` it renders and, for a lazy `() => import(…)`, the `spec` imported, the parent routes' components it
/// renders inside (outermost first), and the 1-based line of its `path` field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct VueRouteEntry {
    pub(super) path: String,
    pub(super) name: Option<String>,
    pub(super) component: Option<String>,
    pub(super) spec: Option<String>,
    pub(super) layouts: Vec<VueLayout>,
    pub(super) line: u32,
}
