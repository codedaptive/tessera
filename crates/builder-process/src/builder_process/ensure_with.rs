//! `ensure_with`: the `ensure` request, for a caller and for a resend.

use super::build_ask::BuildAsk;
use super::client_rpc::client_rpc;
use super::client_shared::ClientShared;
use super::record_outcome::record_outcome;
use ::builder::BuilderRequest;
use ::builder::EnsureOutcome;
use ::watch_sync::WatchSyncError;

/// The fork's `ensure`: asks the builder for `ask`'s path in its index folder (with the session's anchor root when
/// the call has one) and records the answer under that folder for a restarted builder (`record_outcome`). Never
/// fails: a builder that is down past the up wait, exits, does not answer within the ensure timeout, or answers
/// something unreadable is logged and answers `none`.
pub(super) fn ensure_with(shared: &ClientShared, ask: BuildAsk) -> EnsureOutcome {
    let request = |id| BuilderRequest::Ensure {
        id,
        project_path: ask.project_path.clone(),
        anchor_root: ask.anchor_root.clone(),
        folder: ask.folder.clone(),
    };
    let answer = client_rpc(shared, request, Some(shared.options.timings.ensure_timeout)).and_then(|result| {
        serde_json::from_value::<EnsureOutcome>(result.unwrap_or_default())
            .map_err(|e| WatchSyncError::Failed(format!("an unreadable answer: {e}")))
    });
    match answer {
        Ok(outcome) => {
            record_outcome(&mut shared.lock(), &outcome, ask);
            outcome
        }
        Err(e) => {
            shared.log(&format!("ensure of {} failed: {}", ask.project_path, e.message()));
            EnsureOutcome::NoIndex { worktree: None, unbuilt: None }
        }
    }
}
