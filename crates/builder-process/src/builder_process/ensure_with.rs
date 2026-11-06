//! `ensure_with`: the `ensure` request, for a caller and for a resend.

use super::client_rpc::client_rpc;
use super::client_shared::ClientShared;
use super::record_outcome::record_outcome;
use ::builder::BuilderRequest;
use ::builder::EnsureOutcome;
use ::watch_sync::WatchSyncError;

/// The fork's `ensure`: asks the builder for `project_path` (with the session's `anchor_root` when the call has one)
/// and records the answer for a restarted builder (`record_outcome`). Never fails: a builder that is down past the
/// up wait, exits, does not answer within the ensure timeout, or answers something unreadable is logged and answers
/// `none`.
pub(super) fn ensure_with(shared: &ClientShared, project_path: &str, anchor_root: Option<&str>) -> EnsureOutcome {
    let request = |id| BuilderRequest::Ensure {
        id,
        project_path: project_path.to_string(),
        anchor_root: anchor_root.map(str::to_string),
    };
    let answer = client_rpc(shared, request, Some(shared.options.timings.ensure_timeout)).and_then(|result| {
        serde_json::from_value::<EnsureOutcome>(result.unwrap_or_default())
            .map_err(|e| WatchSyncError::Failed(format!("an unreadable answer: {e}")))
    });
    match answer {
        Ok(outcome) => {
            record_outcome(&mut shared.lock(), &outcome, project_path, anchor_root);
            outcome
        }
        Err(e) => {
            shared.log(&format!("ensure of {project_path} failed: {}", e.message()));
            EnsureOutcome::NoIndex { worktree: None, unbuilt: None }
        }
    }
}
