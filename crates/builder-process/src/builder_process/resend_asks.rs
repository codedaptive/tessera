//! `resend_asks`: what a new builder is asked for.

use super::build_ask::BuildAsk;
use super::client_state::ClientState;

/// The fork's `resendRoots`: every held root and folder (asked for by the root itself, in that folder), then every
/// build the old builder was asked for, oldest first, each with its folder. The builds are forgotten here: the
/// `ensure` sent for each records its new answer.
pub(super) fn resend_asks(state: &mut ClientState) -> Vec<BuildAsk> {
    let mut held: Vec<&(String, Option<String>)> = state.held.values().collect();
    held.sort();
    let mut asks: Vec<BuildAsk> = held
        .into_iter()
        .map(|(root, folder)| BuildAsk { project_path: root.clone(), anchor_root: None, folder: folder.clone() })
        .collect();
    asks.extend(state.building.drain(..).map(|(_, ask)| ask));
    asks
}
