//! `ls_files_staged`: a repo's tracked entries with their modes.

use std::path::Path;

use crate::extract::discover::run_git;

/// The fork's `lsFilesStaged`: `git ls-files -z -s --recurse-submodules`, and without `--recurse-submodules` when
/// that fails (git before 2.36 refuses the pair whatever the repo holds; failing the whole listing would silently drop
/// files). The modes matter: gitlinks are entries of mode `160000`. `None` when both fail.
pub(in crate::extract::discover) fn ls_files_staged(repo_dir: &Path) -> Option<String> {
    run_git(repo_dir, &["ls-files", "-z", "-s", "--recurse-submodules"])
        .or_else(|| run_git(repo_dir, &["ls-files", "-z", "-s"]))
}
