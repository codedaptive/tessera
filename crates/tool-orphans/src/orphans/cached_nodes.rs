//! `cached_nodes`: nodes by id, read once per run (fork orphans.ts `nodes`).

use super::run_state::RunState;
use super::with_details::with_details;
use super::OrphanNode;
use store::StoreError;

/// The nodes with `ids`, in order; ids the index does not hold are left out. Ids not yet cached are read in one batch.
pub(super) fn cached_nodes(st: &mut RunState<'_>, ids: &[String]) -> Result<Vec<OrphanNode>, StoreError> {
    let missing: Vec<String> = ids.iter().filter(|id| !st.nodes.contains_key(*id)).cloned().collect();
    if !missing.is_empty() {
        let raw = st.store.nodes_by_ids(&missing)?;
        with_details(st, &raw)?;
    }
    Ok(ids.iter().filter_map(|id| st.nodes.get(id).cloned()).collect())
}
