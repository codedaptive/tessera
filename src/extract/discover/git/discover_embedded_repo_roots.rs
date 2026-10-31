//! `discover_embedded_repo_roots`: every embedded repo root below a git root.

use std::path::Path;

use crate::extract::discover::build_default_ignore;
use crate::extract::discover::classify_git_dir;
use crate::extract::discover::GitDirKind;
use crate::extract::discover::defaults_only_ignore;
use crate::extract::discover::find_ignored_embedded_repos;
use crate::extract::discover::find_nested_git_repos;
use crate::extract::discover::GitignoreRules;
use crate::extract::discover::gitlink_embedded_repo_skipped;
use crate::extract::discover::is_whole_cwd_entry;
use crate::extract::discover::ls_files_staged;
use crate::extract::discover::normalize_path;
use crate::extract::discover::optional_rules;
use crate::extract::discover::run_git;
use crate::extract::discover::staged_entries;
use crate::extract::discover::ScanConfig;

/// The fork's `discoverEmbeddedRepoRoots`: the embedded repo roots below `root` (root-relative, trailing slash),
/// found the way the scan finds them, recursively: untracked clones, tracked gitlinks with a checkout that the scope
/// rules keep, and the repos under ignored folders the project opted in (`include_ignored`); otherwise `.gitignore`
/// is respected. Empty for a root git does not know: the directory walk reaches nested repos there itself.
pub fn discover_embedded_repo_roots(root: &Path, config: &ScanConfig) -> Vec<String> {
    if run_git(root, &["rev-parse", "--git-dir"]).is_none() {
        return Vec::new();
    }
    let include_ignored = optional_rules(&config.include_ignored);
    let mut out = Vec::new();
    visit(root, "", include_ignored.as_ref(), &mut out);
    out
}

fn visit(repo: &Path, prefix: &str, include_ignored: Option<&GitignoreRules>, out: &mut Vec<String>) {
    let defaults = defaults_only_ignore();
    let mut candidates = Vec::new();
    if let Some(listing) = run_git(repo, &["ls-files", "-z", "-o", "--exclude-standard", "--directory"]) {
        for entry in listing.split('\0') {
            if entry.ends_with('/') && !is_whole_cwd_entry(entry) && !defaults.ignores(entry) {
                candidates.extend(find_nested_git_repos(&repo.join(entry), entry));
            }
        }
    }
    if let Some(staged) = ls_files_staged(repo) {
        let repo_ignore = build_default_ignore(repo);
        for (rel, is_gitlink) in staged_entries(&staged) {
            let rel_dir = if rel.ends_with('/') { rel.to_string() } else { format!("{rel}/") };
            if is_gitlink
                && !gitlink_embedded_repo_skipped(&rel_dir, prefix, &defaults, &repo_ignore, include_ignored)
                && classify_git_dir(&repo.join(rel)) == GitDirKind::Embedded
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
