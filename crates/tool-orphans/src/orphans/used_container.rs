//! `used_container`: whether an added symbol's containing type is used (fork orphans.ts `findOrphans`, the
//! constructor rule).

use super::counted_uses::counted_uses;
use super::run_state::RunState;
use super::OrphanNode;

/// Whether one of `s`'s containing types has a counted use.
pub(super) fn used_container(st: &mut RunState<'_>, s: &OrphanNode) -> bool {
    let types = st.containing.get(&s.id).cloned().unwrap_or_default();
    types.iter().any(|t| !counted_uses(st, t).is_empty())
}
