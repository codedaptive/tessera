//! The completeness an answer rule 45 does not name carries: `incomplete-index` alone, and only from an
//! incomplete or unrecorded index (SPEC-codegraph-server rule 56).

use ::store::LayerState;
use ::tool_support::completeness::Completeness;

/// `Some` completeness holding only `incomplete-index` when any layer of `states` shows its last job unfinished or
/// not recorded (`Completeness::add_state` with no stale files, so `stale` is never among its reasons); `None` when
/// every layer finished, so the answer gives no completeness and never prints `Complete.`.
pub fn incomplete_index_alone(states: &[LayerState]) -> Option<Completeness> {
    let mut completeness = Completeness::default();
    completeness.add_state(states, &[]);
    (!completeness.is_complete()).then_some(completeness)
}
