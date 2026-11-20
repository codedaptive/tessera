use super::{read_checkpoint, AnswerCheckpoint, Dirty};
use ::repo_state::{ChangedPath, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use ::vcs::PathContent;
use std::cell::RefCell;
use std::path::{Path, PathBuf};

struct FakeVcs {
    revision: Result<Revision, VcsError>,
    dirty: Result<Vec<String>, VcsError>,
    calls: RefCell<Vec<(&'static str, PathBuf)>>,
    top: Result<PathBuf, VcsError>,
    contents: Result<Vec<PathContent>, VcsError>,
    content_calls: RefCell<Vec<(PathBuf, Vec<String>)>>,
}

impl Vcs for FakeVcs {
    fn revision(&self, root: &Path) -> Result<Revision, VcsError> {
        self.calls.borrow_mut().push(("revision", root.into()));
        self.revision.clone()
    }
    fn dirty_paths(&self, root: &Path) -> Result<Vec<String>, VcsError> {
        self.calls.borrow_mut().push(("dirty_paths", root.into()));
        self.dirty.clone()
    }
    fn changed_between(
        &self,
        _: &Path,
        _: &Revision,
        _: &Revision,
    ) -> Result<Vec<ChangedPath>, VcsError> {
        Err(VcsError::Unavailable)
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
        self.top.clone()
    }
    fn content_ids(&self, root: &Path, paths: &[String]) -> Result<Vec<PathContent>, VcsError> {
        self.content_calls
            .borrow_mut()
            .push((root.into(), paths.to_vec()));
        self.contents.clone()
    }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> {
        Err(VcsError::Unavailable)
    }
}

fn fake(revision: Result<Revision, VcsError>, dirty: Result<Vec<String>, VcsError>) -> FakeVcs {
    FakeVcs {
        revision,
        dirty,
        calls: RefCell::new(vec![]),
        top: Ok(PathBuf::from("/project")),
        contents: Ok(vec![]),
        content_calls: RefCell::new(vec![]),
    }
}

#[test]
fn zut_dirty_root_at_top_hashes_content() {
    let mut vcs = fake(Ok(Revision("head".into())), Ok(vec!["a.rs".into()]));
    vcs.contents = Ok(vec![PathContent::Id(
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
    )]);
    let root = Path::new("/project");
    // Input: a.rs\0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n
    assert_eq!(
        read_checkpoint(root, &vcs, || Some(0)).dirty,
        Dirty::Hash("d454b28f6ed64468904d35027448f6c0f4fb12a9fa20c7bd0b3f1b9c7af068cf".into())
    );
    assert_eq!(
        *vcs.content_calls.borrow(),
        vec![(root.into(), vec!["a.rs".into()])]
    );
}

#[test]
fn zut_dirty_subproject_passes_top_relative_paths_in_original_order() {
    let mut vcs = fake(
        Ok(Revision("head".into())),
        Ok(vec!["b.rs".into(), "a.rs".into()]),
    );
    vcs.contents = Ok(vec![
        PathContent::Missing,
        PathContent::Id("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into()),
    ]);
    let root = Path::new("/project/sub");
    // Input: sub/a.rs\0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\nsub/b.rs\00000000000000000000000000000000000000000\n
    assert_eq!(
        read_checkpoint(root, &vcs, || Some(0)).dirty,
        Dirty::Hash("7a21cc30fa4a107e3f5660acfc55a5432acecd72ad0d565885973f6a498bffe1".into())
    );
    assert_eq!(
        *vcs.content_calls.borrow(),
        vec![(root.into(), vec!["sub/b.rs".into(), "sub/a.rs".into()])]
    );
}

#[test]
fn zut_clean_paths_skip_content_ids() {
    let vcs = fake(Ok(Revision("head".into())), Ok(vec![]));
    assert_eq!(
        read_checkpoint(Path::new("/project"), &vcs, || Some(0)).dirty,
        Dirty::None
    );
    assert!(vcs.content_calls.borrow().is_empty());
}

#[test]
fn zut_dirty_paths_failure_is_clean() {
    let vcs = fake(Ok(Revision("head".into())), Err(VcsError::Unavailable));
    assert_eq!(
        read_checkpoint(Path::new("/project"), &vcs, || Some(0)).dirty,
        Dirty::None
    );
    assert!(vcs.content_calls.borrow().is_empty());
}

#[test]
fn zut_content_ids_failure_is_clean() {
    let mut vcs = fake(Ok(Revision("head".into())), Ok(vec!["a.rs".into()]));
    vcs.contents = Err(VcsError::Unavailable);
    assert_eq!(
        read_checkpoint(Path::new("/project"), &vcs, || Some(0)).dirty,
        Dirty::None
    );
}

#[test]
fn zut_working_copy_root_failure_is_clean() {
    let mut vcs = fake(Ok(Revision("head".into())), Ok(vec!["a.rs".into()]));
    vcs.top = Err(VcsError::Unavailable);
    assert_eq!(
        read_checkpoint(Path::new("/project"), &vcs, || Some(0)).dirty,
        Dirty::None
    );
    assert!(vcs.content_calls.borrow().is_empty());
}

#[test]
fn zut_trims_head_hashes_dirty_and_passes_root_to_revision_and_dirty_paths() {
    let mut vcs = fake(
        Ok(Revision("  abc123 \n".into())),
        Ok(vec!["file.rs".into()]),
    );
    vcs.contents = Ok(vec![PathContent::Id(
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
    )]);
    let root = Path::new("/project/subdir");
    // Input: subdir/file.rs\0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n
    assert_eq!(
        read_checkpoint(root, &vcs, || Some(2)),
        AnswerCheckpoint {
            head: Some("abc123".into()),
            dirty: Dirty::Hash(
                "a27117fc13be4e03b11435907b8c6c50e90cb7454b89b8758eee2d1245f793a7".into()
            ),
            pending: Some(2),
            fresh: false,
            waited_ms: 0,
            timed_out: false,
            sync_error: None,
        }
    );
    let calls = vcs.calls.borrow();
    assert_eq!(calls.len(), 2);
    assert!(calls.contains(&("revision", root.into())));
    assert!(calls.contains(&("dirty_paths", root.into())));
}

#[test]
fn empty_head_and_clean_paths_with_zero_pending_are_fresh() {
    let vcs = fake(Ok(Revision("  ".into())), Ok(vec![]));
    assert_eq!(
        read_checkpoint(Path::new("/project"), &vcs, || Some(0)),
        AnswerCheckpoint {
            head: None,
            dirty: Dirty::None,
            pending: Some(0),
            fresh: true,
            waited_ms: 0,
            timed_out: false,
            sync_error: None,
        }
    );
}

#[test]
fn vcs_failures_and_unknown_pending_default_to_none_and_not_fresh() {
    let vcs = fake(Err(VcsError::Unavailable), Err(VcsError::Unavailable));
    assert_eq!(
        read_checkpoint(Path::new("/project"), &vcs, || None),
        AnswerCheckpoint {
            head: None,
            dirty: Dirty::None,
            pending: None,
            fresh: false,
            waited_ms: 0,
            timed_out: false,
            sync_error: None,
        }
    );
}
