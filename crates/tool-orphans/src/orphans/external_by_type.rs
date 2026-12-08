//! `external_by_type`: the failed `extends` / `implements` references of the members' conforming types (fork
//! orphans.ts `findOrphans`, the external-conformance table).

use super::conforming_types::conforming_types;
use super::member_kinds::MEMBER_KINDS;
use super::run_state::RunState;
use super::OrphanNode;
use std::collections::{HashMap, HashSet};
use store::StoreError;

/// The external conformances, by type id, of the conforming types of every method or function in `nodes`, read in
/// one `external_conformances` batch over those type ids, each once.
pub(super) fn external_by_type(
    st: &mut RunState<'_>,
    nodes: &[OrphanNode],
) -> Result<HashMap<String, Vec<String>>, StoreError> {
    let mut member_types = Vec::new();
    let mut seen = HashSet::new();
    for s in nodes.iter().filter(|s| MEMBER_KINDS.contains(&s.kind.as_str())) {
        member_types.extend(conforming_types(st, s).into_iter().map(|t| t.id).filter(|id| seen.insert(id.clone())));
    }
    st.store.external_conformances(&member_types)
}
