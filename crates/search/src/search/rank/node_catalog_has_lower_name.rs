//! Exact known-name checks use SQLite-compatible ASCII folding, not fuzzy search.

use super::NodeCatalog;

impl NodeCatalog {
    pub(crate) fn has_lower_name(&self, name: &str) -> bool {
        self.by_lower_name.contains_key(&name.to_ascii_lowercase())
    }
}
