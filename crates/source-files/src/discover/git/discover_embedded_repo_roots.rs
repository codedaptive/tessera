//! `discover_embedded_repo_roots`: every embedded repo root below a git root.

use std::path::Path;

use crate::discover::build_default_ignore;
use crate::discover::classify_git_dir;
use crate::discover::GitDirKind;
use crate::discover::defaults_only_ignore;
use crate::discover::find_ignored_embedded_repos;
use crate::discover::find_nested_git_repos;
use ::shared::GitignoreRules;
use crate::discover::gitlink_embedded_repo_skipped;
use crate::discover::normalize_path;
use crate::discover::optional_rules;
use crate::discover::ScanConfig;
use vcs::{GitVcs, Vcs};

/// The fork's `discoverEmbeddedRepoRoots`: the embedded repo roots below `root` (root-relative, trailing slash),
/// found the way the scan finds them, recursively: untracked clones, tracked gitlinks with a checkout that the scope
/// rules keep, and the repos under ignored folders the project opted in (`include_ignored`); otherwise `.gitignore`
/// is respected. Empty for a root git does not know: the directory walk reaches nested repos there itself.
pub fn discover_embedded_repo_roots(root: &Path, config: &ScanConfig) -> Vec<String> {
    if GitVcs::default().shared_store(root).is_err() {
        return Vec::new();
    }
    let include_ignored = optional_rules(&config.include_ignored);
    let mut out = Vec::new();
    visit(root, "", include_ignored.as_ref(), &mut out);
    out
}

fn visit(repo: &Path, prefix: &str, include_ignored: Option<&GitignoreRules>, out: &mut Vec<String>) {
    let defaults = defaults_only_ignore();
    let vcs = GitVcs::default();
    let mut candidates = Vec::new();
    if let Ok(listing) = vcs.untracked_folders(repo) {
        for entry in &listing {
            if entry.ends_with('/') && !defaults.ignores(entry) {
                candidates.extend(find_nested_git_repos(&repo.join(entry), entry));
            }
        }
    }
    if let Ok(nested) = vcs.nested_repositories(repo) {
        let repo_ignore = build_default_ignore(repo);
        for rel in nested {
            let rel_dir = if rel.ends_with('/') { rel.clone() } else { format!("{rel}/") };
            if !gitlink_embedded_repo_skipped(&rel_dir, prefix, &defaults, &repo_ignore, include_ignored)
                && classify_git_dir(&repo.join(&rel)) == GitDirKind::Embedded
            {
                candidates.push(rel_dir);
            }
        }
    }
    candidates.extend(find_ignored_embedded_repos(repo, include_ignored, prefix));
    for rel in candidates {
        let full = normalize_path(&format!("{prefix}{rel}"));
        out.push(full.clone());
        visit(&repo.join(&rel), &full, include_ignored, out);
    }
}
