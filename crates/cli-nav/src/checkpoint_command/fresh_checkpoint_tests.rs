use super::{fresh_checkpoint::fresh_checkpoint, fresh_outcome::FreshOutcome};
use repo_state::{fake_vcs::FakeVcs, Revision};
use std::path::{Path, PathBuf};
use tool_support::checkpoint::{AnswerCheckpoint, Dirty};
use vcs::{ChangedPath, PathContent, SiblingWorkingCopy, UncommittedPath, VcsError, WorkingCopyFiles};

#[test]
fn zut_copies_wait_fields_and_head() {
    let vcs = FakeVcs { revision: Box::new(|_| Ok(Revision("abc123".into()))), dirty_paths: Box::new(|_| Ok(vec!["file.rs".into()])), ..FakeVcs::default() };
    let outcome = FreshOutcome { pending: Some(2), waited_ms: 42, timed_out: true, sync_error: Some("boom".into()), settled: None };
    let cp = fresh_checkpoint(Path::new("/project"), &vcs, &outcome);
    assert_eq!(cp.head.as_deref(), Some("abc123"));
    assert_eq!(cp.pending, Some(2));
    assert!(!cp.fresh);
    assert_eq!(cp.waited_ms, 42);
    assert!(cp.timed_out);
    assert_eq!(cp.sync_error.as_deref(), Some("boom"));
}

struct DirtyVcs;

impl ::repo_state::Vcs for DirtyVcs {
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
        Ok(Revision("abc123".into()))
    }

    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Ok(vec!["b.rs".into(), "a.rs".into()])
    }

    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn ignored_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn nested_repositories(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn untracked_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> {
        Ok(PathBuf::from("/project"))
    }

    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn content_ids(&self, _: &Path, paths: &[String]) -> Result<Vec<PathContent>, VcsError> {
        paths.iter().map(|path| match path.as_str() {
            "a.rs" => Ok(PathContent::Id("ce013625030ba8dba906f756967f9e9ca394464a".into())),
            "b.rs" => Ok(PathContent::Missing),
            _ => Err(VcsError::Unavailable),
        }).collect()
    }

    // The same two paths and contents as dirty_paths and content_ids above, in the fork's hash order (sorted by path,
    // checkpoint.ts:220), so the test below expects one hash whether read_dirty reads dirty_paths and content_ids or
    // reads uncommitted_paths.
    fn uncommitted_paths(&self, _: &Path) -> Result<Vec<UncommittedPath>, VcsError> {
        Ok(vec![
            UncommittedPath { path: b"a.rs".to_vec(), content: PathContent::Id("ce013625030ba8dba906f756967f9e9ca394464a".into()) },
            UncommittedPath { path: b"b.rs".to_vec(), content: PathContent::Missing },
        ])
    }
}

#[test]
fn zut_fresh_checkpoint_reports_fork_dirty_hash_for_dirty_tree() {
    let outcome = FreshOutcome { pending: Some(0), waited_ms: 42, timed_out: true, sync_error: Some("boom".into()), settled: None };
    let cp = fresh_checkpoint(Path::new("/project"), &DirtyVcs, &outcome);
    // The fork's computeUncommittedHash (fork 4fdda779 checkpoint.ts:196-230): entries sorted by path (:220), each
    // `${path}\0${blob}\n`, a gone file's blob forty zeros (DELETED_BLOB, :59), sha256 hex. Input:
    // a.rs\0ce013625030ba8dba906f756967f9e9ca394464a\nb.rs\0<40 zeros>\n
    assert_eq!(cp.dirty, Dirty::Hash("ea3b0999671945a5cfced03494c4bdd2fdb7e67ae5f76c675c0648e570e3a69a".into()));
    assert_eq!(cp.pending, Some(0));
    assert!(cp.fresh);
    assert_eq!(cp.waited_ms, 42);
    assert!(cp.timed_out);
    assert_eq!(cp.sync_error.as_deref(), Some("boom"));
}

#[test]
fn zut_zero_pending_is_fresh_even_when_wait_metadata_is_present() {
    let vcs = FakeVcs { revision: Box::new(|_| Ok(Revision("abc123".into()))), dirty_paths: Box::new(|_| Ok(vec![])), ..FakeVcs::default() };
    let outcome = FreshOutcome { pending: Some(0), waited_ms: 3, timed_out: true, sync_error: None, settled: None };
    assert_eq!(fresh_checkpoint(Path::new("/project"), &vcs, &outcome), AnswerCheckpoint { head: Some("abc123".into()), dirty: Dirty::None, pending: Some(0), fresh: true, waited_ms: 3, timed_out: true, sync_error: None });
}
