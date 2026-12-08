//! `status_completeness`: whether `status` reports the index as possibly incomplete.

use ::store::LayerState;
use ::tool_support::completeness::Completeness;

/// The completeness of the layers `states`, only when some layer is not complete (SPEC-codegraph-server rule 56: its
/// last job did not finish, or none is recorded finished); `None` when every layer is complete. The text's
/// completeness line and the JSON's `completeness` member share it.
pub(super) fn status_completeness(states: &[LayerState]) -> Option<Completeness> {
    let mut completeness = Completeness::default();
    completeness.add_state(states, &[]);
    (!completeness.is_complete()).then_some(completeness)
}
