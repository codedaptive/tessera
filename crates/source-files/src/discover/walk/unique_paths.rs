//! `UniquePaths`: paths in first-seen order, each once.

use std::collections::HashSet;

/// An insertion-ordered set of paths (`insert` adds one), the role a JavaScript `Set` plays in the fork's discovery.
#[derive(Debug, Default)]
pub(in crate::extract::discover) struct UniquePaths {
    pub(in crate::extract::discover) seen: HashSet<String>,
    pub(in crate::extract::discover) order: Vec<String>,
}
