use super::{fresh_checkpoint::fresh_checkpoint, fresh_outcome::FreshOutcome};
use repo_state::{fake_vcs::FakeVcs, Revision};
use std::path::Path;
use tool_support::checkpoint::{AnswerCheckpoint, Dirty};

#[test]
fn rit_copies_wait_fields_and_reads_dirty_revision_and_pending() {
    let vcs = FakeVcs { revision: Box::new(|_| Ok(Revision("abc123".into()))), dirty_paths: Box::new(|_| Ok(vec!["file.rs".into()])), ..FakeVcs::default() };
    let outcome = FreshOutcome { pending: Some(2), waited_ms: 42, timed_out: true, sync_error: Some("boom".into()), settled: None };
    assert_eq!(fresh_checkpoint(Path::new("/project"), &vcs, &outcome), AnswerCheckpoint { head: Some("abc123".into()), dirty: Dirty::Unknown, pending: Some(2), fresh: false, waited_ms: 42, timed_out: true, sync_error: Some("boom".into()) });
}

#[test]
fn rit_zero_pending_is_fresh_even_when_wait_metadata_is_present() {
    let vcs = FakeVcs { revision: Box::new(|_| Ok(Revision("abc123".into()))), dirty_paths: Box::new(|_| Ok(vec![])), ..FakeVcs::default() };
    let outcome = FreshOutcome { pending: Some(0), waited_ms: 3, timed_out: true, sync_error: None, settled: None };
    assert_eq!(fresh_checkpoint(Path::new("/project"), &vcs, &outcome), AnswerCheckpoint { head: Some("abc123".into()), dirty: Dirty::None, pending: Some(0), fresh: true, waited_ms: 3, timed_out: true, sync_error: None });
}
