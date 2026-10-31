//! `collect_git_files`: the git-visible files of a repo and of the repos embedded in it.

use std::path::Path;

use crate::extract::discover::build_default_ignore;
use crate::extract::discover::classify_git_dir;
use crate::extract::discover::GitDirKind;
use crate::extract::discover::defaults_only_ignore;
use crate::extract::discover::find_ignored_embedded_repos;
use crate::extract::discover::GitignoreRules;
use crate::extract::discover::gitlink_embedded_repo_skipped;
use crate::extract::discover::ls_files_staged;
use crate::extract::discover::normalize_path;
use crate::extract::discover::run_git;
use crate::extract::discover::staged_entries;
use crate::extract::discover::UniquePaths;

/// The fork's `collectGitFiles`: adds to `files`, each path prefixed with `prefix` so it stays relative to the scan
/// root, the tracked files of `repo_dir` (active submodules expanded) and its untracked, not-ignored files; then
/// recurses into the repos embedded in it, recording each root in `embedded_roots`: an untracked nested clone (git
/// lists it as one `dir/` entry and will not descend), a tracked gitlink with a checkout on disk that
/// `--recurse-submodules` left unexpanded (`git add`ed without `.gitmodules`, or an inactive submodule) unless the
/// scope rules skip it, and the repos the project opted in under ignored folders. Worktrees and default-ignored
/// places are never entered. `None` when a git listing fails, which sends the caller to the directory walk.
pub(in crate::extract::discover) fn collect_git_files(
    repo_dir: &Path,
    prefix: &str,
    files: &mut UniquePaths,
    embedded_roots: &mut Vec<String>,
    include_ignored: Option<&GitignoreRules>,
) -> Option<()> {
    let tracked = ls_files_staged(repo_dir)?;
    let mut gitlinks = Vec::new();
    for (rel, is_gitlink) in staged_entries(&tracked) {
        if is_gitlink {
            gitlinks.push(rel.to_string());
        } else {
            files.insert(normalize_path(&format!("{prefix}{rel}")));
        }
    }

    let defaults = defaults_only_ignore();
    let mut embedded = Vec::new();
    let untracked = run_git(repo_dir, &["ls-files", "-z", "-o", "--exclude-standard"])?;
    for rel in untracked.split('\0').filter(|rel| !rel.is_empty()) {
        if !rel.ends_with('/') {
            files.insert(normalize_path(&format!("{prefix}{rel}")));
        } else if classify_git_dir(&repo_dir.join(rel)) == GitDirKind::Embedded && !defaults.ignores(rel) {
            embedded.push(rel.to_string());
        }
    }

    if !gitlinks.is_empty() {
        let repo_ignore = build_default_ignore(repo_dir);
        for rel in gitlinks {
            let rel_dir = if rel.ends_with('/') { rel } else { format!("{rel}/") };
            if !gitlink_embedded_repo_skipped(&rel_dir, prefix, &defaults, &repo_ignore, include_ignored)
                && classify_git_dir(&repo_dir.join(&rel_dir)) == GitDirKind::Embedded
            {
                embedded.push(rel_dir);
            }
        }
    }
    embedded.extend(find_ignored_embedded_repos(repo_dir, include_ignored, prefix));

    for rel in embedded {
        let child_prefix = format!("{prefix}{rel}");
        embedded_roots.push(normalize_path(&child_prefix));
        collect_git_files(&repo_dir.join(&rel), &child_prefix, files, embedded_roots, include_ignored)?;
    }
    Some(())
}
