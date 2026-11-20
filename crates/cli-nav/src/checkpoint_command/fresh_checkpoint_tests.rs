use super::{fresh_checkpoint::fresh_checkpoint, fresh_outcome::FreshOutcome};
use repo_state::{fake_vcs::FakeVcs, Revision};
use std::path::Path;
use tool_support::checkpoint::{read_checkpoint, AnswerCheckpoint, Dirty};

#[test]
fn rit_copies_wait_fields_and_passes_through_checkpoint_fields() {
    let vcs = FakeVcs { revision: Box::new(|_| Ok(Revision("abc123".into()))), dirty_paths: Box::new(|_| Ok(vec!["file.rs".into()])), ..FakeVcs::default() };
    let outcome = FreshOutcome { pending: Some(2), waited_ms: 42, timed_out: true, sync_error: Some("boom".into()), settled: None };
    let cp = fresh_checkpoint(Path::new("/project"), &vcs, &outcome);
    assert_eq!(cp.head.as_deref(), Some("abc123"));
    assert_eq!(cp.pending, Some(2));
    assert!(!cp.fresh);
    assert_eq!(cp.waited_ms, 42);
    assert!(cp.timed_out);
    assert_eq!(cp.sync_error.as_deref(), Some("boom"));
    // Pass-through only: FakeVcs answers no content ids, so the hash value (and whether this fixture yields one) is
    // tool-support's read_checkpoint contract (tools-checkpoint-dirty-hash), not this test's.
    assert_eq!(cp.dirty, read_checkpoint(Path::new("/project"), &vcs, || Some(2)).dirty);
}

#[test]
fn rit_zero_pending_is_fresh_even_when_wait_metadata_is_present() {
    let vcs = FakeVcs { revision: Box::new(|_| Ok(Revision("abc123".into()))), dirty_paths: Box::new(|_| Ok(vec![])), ..FakeVcs::default() };
    let outcome = FreshOutcome { pending: Some(0), waited_ms: 3, timed_out: true, sync_error: None, settled: None };
    assert_eq!(fresh_checkpoint(Path::new("/project"), &vcs, &outcome), AnswerCheckpoint { head: Some("abc123".into()), dirty: Dirty::None, pending: Some(0), fresh: true, waited_ms: 3, timed_out: true, sync_error: None });
}
