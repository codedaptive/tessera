//! `LayeredStore::layered_distinct_node_names`: every node name of the stack, once.

use std::collections::{BTreeSet, HashSet};

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    /// The distinct names of the stack's node rows, each once, in ascending byte order: the overlay's names, and the
    /// base's names that keep at least one base node row the overlay does not leave out (`hides_node_row`). Only a
    /// name of a hidden or replaced base node (`ShadowedReads::nodes`, `replaced`) can lose its last row, so only
    /// those names are checked against the base's nodes of that name.
    pub(super) fn layered_distinct_node_names(&self) -> Result<Vec<String>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let hidden: HashSet<&str> = shadow.nodes.iter().chain(&shadow.replaced).map(|node| node.name.as_str()).collect();
        let mut names: BTreeSet<String> = self.overlay.distinct_node_names()?.into_iter().collect();
        for name in self.base.distinct_node_names()? {
            if names.contains(&name) {
                continue;
            }
            let visible = !hidden.contains(name.as_str())
                || self.base.nodes_by_name(&name)?.iter().any(|node| !shadow.hides_node_row(&node.id));
            if visible {
                names.insert(name);
            }
        }
        Ok(names.into_iter().collect())
    }
}
