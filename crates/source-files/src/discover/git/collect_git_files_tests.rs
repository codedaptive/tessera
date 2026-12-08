use std::fs;

use crate::discover::collect_git_files;
use crate::discover::UniquePaths;
use ccvcslib::{ChangedPath, GitVcs, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use std::path::{Path, PathBuf};

struct ListsGitParts;

impl Vcs for ListsGitParts {
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> {
        Ok(WorkingCopyFiles {
            tracked: vec!["a/.git/tracked.ts".into(), "tracked.ts".into()],
            untracked: vec!["a/.git/new.ts".into(), "new.ts".into()],
            ..WorkingCopyFiles::default()
        })
    }
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> { Err(VcsError::Unavailable) }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> { Err(VcsError::Unavailable) }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> { Err(VcsError::Unavailable) }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> { Err(VcsError::Unavailable) }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> { Err(VcsError::Unavailable) }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<String>, VcsError> { Err(VcsError::Unavailable) }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> { Err(VcsError::Unavailable) }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> { Err(VcsError::Unavailable) }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> { Err(VcsError::Unavailable) }
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> { Err(VcsError::Unavailable) }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { Err(VcsError::Unavailable) }
}

mod integration {
    use super::*;

    #[test]
    fn collect_git_files_skips_git_and_index_parts_in_files_and_embedded_roots() {
        let tree = shared::test_repo::TempDir::new("collect-git-index-skip");
        let root = &tree.path;
        for path in [
            ".codegraph/tracked.ts", ".codegraph/new.ts", ".codegraph-wsl/tracked.ts",
            ".codegraph-wsl/new.ts", ".idx/tracked.ts", ".idx/new.ts", ".idx/clone/inside.ts",
            "tracked.ts", "new.ts",
        ] {
            let file = root.join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, "x").unwrap();
        }
        shared::test_repo::git(root, &["init", "-q"]);
        shared::test_repo::git(&root.join(".idx/clone"), &["init", "-q"]);
        shared::test_repo::git(root, &["add", "-f", ".codegraph/tracked.ts", ".codegraph-wsl/tracked.ts", ".idx/tracked.ts", "tracked.ts"]);
        let (mut actual, mut embedded) = (UniquePaths::default(), Vec::new());
        collect_git_files(&GitVcs::default(), root, "prefix/", &mut actual, &mut embedded, None, ".idx").unwrap();
        actual.order.sort();

        let (mut fake_files, mut fake_embedded) = (UniquePaths::default(), Vec::new());
        collect_git_files(&ListsGitParts, root, "prefix/", &mut fake_files, &mut fake_embedded, None, ".idx").unwrap();
        fake_files.order.sort();
        assert_eq!(
            (actual.order, embedded, fake_files.order, fake_embedded),
            (vec!["prefix/new.ts".to_string(), "prefix/tracked.ts".to_string()], Vec::<String>::new(),
             vec!["prefix/new.ts".to_string(), "prefix/tracked.ts".to_string()], Vec::<String>::new())
        );
    }

    #[test]
    fn lists_tracked_and_untracked_files_and_recurses_into_an_untracked_clone() {
        let root = std::env::temp_dir().join(format!("tessera-collect-git-{}", std::process::id()));
        fs::create_dir_all(root.join("sub/src")).unwrap();
        fs::write(root.join("tracked.ts"), "x").unwrap();
        fs::write(root.join("new.ts"), "x").unwrap();
        fs::write(root.join("sub/src/two.ts"), "x").unwrap();
        shared::test_repo::git(&root.join("sub"), &["init", "-q"]);
        shared::test_repo::git(&root, &["init", "-q"]);
        shared::test_repo::git(&root, &["add", "tracked.ts"]);
        let (mut files, mut embedded) = (UniquePaths::default(), Vec::new());
        collect_git_files(&GitVcs::default(), &root, "", &mut files, &mut embedded, None, ".codegraph").unwrap();
        let mut listed = files.order.clone();
        listed.sort();
        assert_eq!(listed, ["new.ts", "sub/src/two.ts", "tracked.ts"]);
        assert_eq!(embedded, ["sub/"]);
        fs::remove_dir_all(&root).unwrap();
    }
}
