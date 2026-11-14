//! `conforming_types`: the types whose conformances count for a member (fork orphans.ts `conformingTypes`).

use super::run_state::RunState;
use super::swift_group::swift_group;
use super::OrphanNode;

/// `s`'s containing types (via `contains`) and, for a Swift type, every node of its Swift group: each once, in
/// first-seen order.
pub(super) fn conforming_types(st: &mut RunState<'_>, s: &OrphanNode) -> Vec<OrphanNode> {
    let mut out: Vec<OrphanNode> = Vec::new();
    for t in st.containing.get(&s.id).cloned().unwrap_or_default() {
        let joined = if t.language == "swift" { swift_group(st, &t) } else { Vec::new() };
        for node in std::iter::once(t).chain(joined) {
            if !out.iter().any(|seen| seen.id == node.id) {
                out.push(node);
            }
        }
    }
    out
}
