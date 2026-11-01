use super::project_ensure_outcome_from_sync::project_ensure_outcome_from_sync;
use super::ProjectEnsureOutcome;
use crate::sync::EnsureOutcome;
use std::path::PathBuf;

#[test]
fn ready_and_building_preserve_the_sync_root_without_resolving_it() {
    let raw = "/not-on-disk/alias/../root";
    assert_eq!(
        project_ensure_outcome_from_sync(EnsureOutcome::Ready { root: raw.into() }),
        ProjectEnsureOutcome::Ready { root: PathBuf::from(raw) }
    );
    assert_eq!(
        project_ensure_outcome_from_sync(EnsureOutcome::Building { root: raw.into() }),
        ProjectEnsureOutcome::Building { root: PathBuf::from(raw) }
    );
}

#[test]
fn current_sync_none_deliberately_supplies_neither_metadata_field() {
    assert_eq!(
        project_ensure_outcome_from_sync(serde_json::from_str::<EnsureOutcome>(r#"{"kind":"none"}"#).unwrap()),
        ProjectEnsureOutcome::None { worktree: None, unbuilt: None }
    );
}
