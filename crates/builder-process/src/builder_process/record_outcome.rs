//! `record_outcome`: remember what an `ensure` answered, so a restarted builder is told the same.

use super::build_ask::BuildAsk;
use super::client_key::client_key;
use super::client_state::ClientState;
use ::builder::EnsureOutcome;

/// The fork's `MAX_BUILDING_ROOTS`: a server asked about many worktrees never remembers more builds than this.
const MAX_BUILDING_ROOTS: usize = 256;

/// The fork's `record`, under the index folder the `ensure` named (`folder`; the outcome carries none): a `ready`
/// root is held in that folder (and no longer building there); a `building` root is remembered with the call's path,
/// anchor and folder, moved to the newest end, the oldest dropped past 256; `none` changes nothing. Nothing is
/// recorded once the client stops.
pub(super) fn record_outcome(state: &mut ClientState, outcome: &EnsureOutcome, ask: BuildAsk) {
    if state.stopping {
        return;
    }
    match outcome {
        EnsureOutcome::Ready { root } => {
            let key = client_key(root, ask.folder.as_deref());
            state.building.retain(|(k, _)| k != &key);
            state.held.insert(key, (root.clone(), ask.folder));
        }
        EnsureOutcome::Building { root } => {
            let key = client_key(root, ask.folder.as_deref());
            state.building.retain(|(k, _)| k != &key);
            state.building.push((key, ask));
            if state.building.len() > MAX_BUILDING_ROOTS {
                state.building.remove(0);
            }
        }
        EnsureOutcome::NoIndex { .. } => {}
    }
}
