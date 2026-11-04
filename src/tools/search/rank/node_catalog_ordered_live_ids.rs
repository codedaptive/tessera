//! FTS evidence is read in live row order and never trusts stale sidecar document ids.

use super::NodeCatalog;

impl NodeCatalog {
    pub(crate) fn ordered_live_ids(&self, ids: Vec<String>) -> Vec<String> {
        let mut ids = ids.into_iter().filter(|id| self.by_id.contains_key(id)).collect::<Vec<_>>();
        ids.sort_by_key(|id| self.by_id.get(id).copied().unwrap_or(usize::MAX));
        ids.dedup();
        ids
    }
}
