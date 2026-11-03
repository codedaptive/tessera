//! `StoreContext::forget_supertypes`.

use super::StoreContext;

impl StoreContext<'_> {
    /// Drops the remembered `get_supertype_nodes` and `get_unresolved_supertype_names` answers of each node in
    /// `node_ids`: the store driver calls it with the sources of the `extends`/`implements` edges it wrote and the
    /// from-nodes of the `extends`/`implements` rows it deleted, so the next read of those nodes goes to the store.
    pub(crate) fn forget_supertypes<'n>(&self, node_ids: impl IntoIterator<Item = &'n str>) {
        if let Ok(mut memo) = self.memo.lock() {
            for id in node_ids {
                memo.supertype_nodes.remove(id);
                memo.supertype_names.remove(id);
            }
        }
    }
}
