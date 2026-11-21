use super::read_dirty::read_dirty;
use super::Dirty;
use ::repo_state::{ChangedPath, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use ::vcs::PathContent;
use std::cell::RefCell;
use std::path::{Path, PathBuf};

struct FakeVcs {
    top: PathBuf,
    content_calls: RefCell<Vec<Vec<String>>>,
}

impl Vcs for FakeVcs {
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Ok(vec!["x.rs".into()])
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
        Ok(self.top.clone())
    }
    fn content_ids(&self, _: &Path, paths: &[String]) -> Result<Vec<PathContent>, VcsError> {
        self.content_calls.borrow_mut().push(paths.to_vec());
        Ok(vec![PathContent::Id(
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
        )])
    }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> {
        Err(VcsError::Unavailable)
    }
}

fn fake(top: &str) -> FakeVcs {
    FakeVcs {
        top: top.into(),
        content_calls: RefCell::new(vec![]),
    }
}

#[test]
fn zut_a_root_two_levels_down_prefixes_both_folders_with_slashes() {
    let vcs = fake("/project");
    // Input: a/b/x.rs\0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n
    assert_eq!(
        read_dirty(Path::new("/project/a/b"), &vcs),
        Dirty::Hash("3f1c6292f98a6acc617f48eca47f24aeb4ac470330602443978447422a9b0caf".into())
    );
    assert_eq!(
        *vcs.content_calls.borrow(),
        vec![vec!["a/b/x.rs".to_string()]]
    );
}

#[test]
fn zut_a_root_outside_the_top_that_does_not_resolve_is_clean() {
    let vcs = fake("/no-such-top-for-read-dirty");
    assert_eq!(
        read_dirty(Path::new("/no-such-root-for-read-dirty/sub"), &vcs),
        Dirty::None
    );
    assert!(vcs.content_calls.borrow().is_empty());
}
