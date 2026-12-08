//! `git_visible_files`: the files git shows for a root, scoped, plus the project's forced-in files.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::discover::collapse_ignored_listing;
use crate::discover::collect_git_files;
use crate::discover::collect_included_files;
use crate::discover::count_unheld_ignored;
use crate::discover::is_ignored_by_enclosing_repo;
use crate::discover::optional_rules;
use crate::discover::UniquePaths;
use crate::discover::build_scope_ignore_with;
use crate::discover::ScanConfig;
use crate::discover::ScopeIgnore;
use ccvcslib::Vcs;

/// The fork's `getGitVisibleFiles`: tracked files (git lists them whatever `.gitignore` says) and untracked-not-ignored
/// ones (git applies every level's `.gitignore` to those; embedded repos entered), filtered by `ScopeIgnore` (whose
/// root matcher reads only the root's `.gitignore`) so the built-in defaults apply to tracked files too and files
/// inside an embedded repo answer to that repo's rules; then the files `include` forces in, every listing asked of
/// `vcs`. Listed paths with a `.git` part or a part that is `.codegraph`, starts with `.codegraph-` or is
/// the index folder `config.index_folder` names are left out (tracked ones too). `None` when `vcs` does not know `root`, when the repo above `root` ignores it, or when a
/// listing fails: the caller walks the directory.
/// With `ignored`, adds the number of ignored paths the index does not hold, counted as the directory walk counts
/// them, from the root repo's ignored listing (the one `build_scope_ignore_with` already took) and the listed files
/// `ScopeIgnore` drops. Ignored untracked paths inside an embedded repo or submodule are not in that listing, so they
/// are not counted.
pub(in crate::discover) fn git_visible_files(
    vcs: &dyn Vcs,
    root: &Path,
    config: &ScanConfig,
    ignored: Option<&mut usize>,
) -> Option<Vec<String>> {
    let top = vcs.working_copy_root(root).ok()?;
    // Compared canonically: git prints the real path, and `root` may reach it through a symlink.
    let same_root = fs::canonicalize(&top).ok() == fs::canonicalize(root).ok();
    if !same_root && is_ignored_by_enclosing_repo(vcs, root) {
        return None;
    }
    let include_ignored = optional_rules(&config.include_ignored);
    let (mut files, mut embedded_roots) = (UniquePaths::default(), Vec::new());
    let folder = &config.index_folder;
    collect_git_files(vcs, root, "", &mut files, &mut embedded_roots, include_ignored.as_ref(), folder)?;
    let scope = build_scope_ignore_with(vcs, root, config, Some(&embedded_roots));
    let (kept, dropped): (Vec<String>, Vec<String>) = files.order.into_iter().partition(|file| !scope.ignores(file));
    let mut visible = UniquePaths::default();
    for file in kept.into_iter().chain(collect_included_files(root, config)) {
        visible.insert(file);
    }
    if let Some(ignored) = ignored {
        *ignored += count_unheld_ignored(root, &pruned_paths(root, &scope, &dropped, folder), &visible.seen, folder);
    }
    Some(visible.order)
}

/// The paths the scope prunes, in the walk's form: git's ignored listing reduced to what the walk counts, and for
/// each dropped file its topmost dropped folder, else the file. The listing gives every ignored entry a trailing `/`,
/// files too, so each path takes its form from disk (a folder ends in `/`, a file does not) and one missing there
/// is left out, as the walk leaves out a broken symlink. A path inside a pruned folder is left out. The listing drops
/// the index folders (`.codegraph`, every `.codegraph-*`, and `folder`).
fn pruned_paths(root: &Path, scope: &ScopeIgnore, dropped: &[String], folder: &str) -> BTreeSet<String> {
    let listed = collapse_ignored_listing(scope.git_ignored_dirs.iter().map(String::as_str), folder);
    let tops = dropped.iter().map(|file| {
        file.match_indices('/').map(|(at, _)| &file[..=at]).find(|folder| scope.ignores(folder)).unwrap_or(file)
    });
    let on_disk: BTreeSet<String> = listed
        .iter()
        .map(String::as_str)
        .chain(tops)
        .filter_map(|path| {
            let path = path.trim_end_matches('/');
            let metadata = fs::metadata(root.join(path)).ok()?;
            Some(if metadata.is_dir() { format!("{path}/") } else { path.to_owned() })
        })
        .collect();
    on_disk
        .iter()
        .filter(|path| !path.match_indices('/').any(|(at, _)| at + 1 < path.len() && on_disk.contains(&path[..=at])))
        .cloned()
        .collect()
}
