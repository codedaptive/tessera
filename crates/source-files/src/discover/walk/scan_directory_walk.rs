//! `scan_directory_walk`: discovery by walking the directory, for a root git does not list.

use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::discover::collect_included_files;
use crate::discover::count_unheld_ignored;
use crate::discover::defaults_only_ignore;
use ::shared::GitignoreRules;
use crate::discover::is_index_folder;
use crate::discover::optional_rules;
use crate::discover::read_gitignore_patterns;
use crate::discover::relative_path;
use crate::discover::UniquePaths;
use crate::discover::build_default_ignore_with;
use crate::discover::tally_skip;
use crate::discover::DefaultIgnore;
use crate::discover::ScanConfig;
use crate::discover::ScanSkipStats;
use crate::is_source_file;
use ccvcslib::Vcs;

/// One ignore matcher and the folder its patterns are relative to.
enum Scoped {
    /// The root's defaults and root rules.
    Default(PathBuf, DefaultIgnore),
    /// The project's `exclude`, or a nested folder's own `.gitignore`.
    Rules(PathBuf, GitignoreRules),
}

struct Walk<'a, 'progress, 'stats> {
    root: &'a Path,
    config: &'a ScanConfig,
    files: UniquePaths,
    visited: HashSet<PathBuf>,
    count: usize,
    on_progress: Option<&'progress mut dyn FnMut(usize, &str)>,
    stats: Option<&'stats mut ScanSkipStats>,
    /// The ignored paths pruned (a folder as `rel/`), recorded only when `stats` is given.
    pruned: BTreeSet<String>,
}

/// The fork's `scanDirectoryWalk`: the source files below `root`, each folder's `.gitignore` applying to everything
/// below it (the root's is in `build_default_ignore_with`, with the defaults and the rule files `vcs` names, so a
/// negation there overrides one), plus the project's `exclude` from the root; `.git` and the index folders
/// `config.index_folder` names are never entered; symlinks are followed, each real folder once. Inside an embedded
/// repo the walk applies the same rules as anywhere below the root (the root's matcher and every folder's
/// `.gitignore` above it, plus `exclude`), as the fork's walk does (fork index.ts:2005-2135), while git's side judges
/// such a repo's files by its own rules. The final `include` union adds no progress events, accepted-count
/// increments or extension tallies: the fork performs this union outside its walk loop, unlike the git-side
/// includes. The ignored tally is taken after the union (`count_unheld_ignored`), so a path the union re-admits is
/// not counted as ignored; a pruned folder's code or data side comes from `defaults_only_ignore`, since the root's
/// matcher bundles the defaults with the root's own rules.
pub(in crate::discover) fn scan_directory_walk(
    vcs: &dyn Vcs,
    root: &Path,
    config: &ScanConfig,
    on_progress: Option<&mut dyn FnMut(usize, &str)>,
    stats: Option<&mut ScanSkipStats>,
) -> Vec<String> {
    let mut base = vec![Scoped::Default(root.to_path_buf(), build_default_ignore_with(vcs, root))];
    if let Some(exclude) = optional_rules(&config.exclude) {
        base.push(Scoped::Rules(root.to_path_buf(), exclude));
    }
    let mut state = Walk {
        root,
        config,
        files: UniquePaths::default(),
        visited: HashSet::new(),
        count: 0,
        on_progress,
        stats,
        pruned: BTreeSet::new(),
    };
    walk(root, &mut base, &mut state);
    for file in collect_included_files(root, config) {
        state.files.insert(file);
    }
    if let Some(stats) = state.stats {
        let defaults = defaults_only_ignore();
        count_unheld_ignored(
            root,
            &state.pruned,
            &state.files.seen,
            &config.index_folder,
            &|rel| defaults.ignores(rel),
            stats,
        );
    }
    state.files.order
}

fn walk(dir: &Path, active: &mut Vec<Scoped>, state: &mut Walk<'_, '_, '_>) {
    let Ok(real) = fs::canonicalize(dir) else {
        return;
    };
    if !state.visited.insert(real) {
        return;
    }
    let pushed = dir != state.root && {
        let lines = read_gitignore_patterns(&dir.join(".gitignore"));
        let has = !lines.is_empty();
        if has {
            active.push(Scoped::Rules(dir.to_path_buf(), GitignoreRules::from_lines(&lines)));
        }
        has
    };
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name == ".git" || is_index_folder(&name, &state.config.index_folder) {
                continue;
            }
            walk_entry(&entry.path(), active, state);
        }
    }
    if pushed {
        active.pop();
    }
}

fn walk_entry(full: &Path, active: &mut Vec<Scoped>, state: &mut Walk<'_, '_, '_>) {
    // Symlinks are followed; a broken one is skipped.
    let Ok(metadata) = fs::metadata(full) else {
        return;
    };
    let Some(rel) = relative_path(state.root, full) else {
        return;
    };
    if metadata.is_dir() {
        if !is_ignored(full, true, active) {
            walk(full, active, state);
        } else if state.stats.is_some() {
            state.pruned.insert(format!("{rel}/"));
        }
    } else if metadata.is_file() && is_ignored(full, false, active) {
        if state.stats.is_some() {
            state.pruned.insert(rel);
        }
    } else if metadata.is_file() {
        if is_source_file(&rel, Some(&state.config.overrides), Some(state.root)) {
            state.files.insert(rel.clone());
            state.count += 1;
            if let Some(progress) = state.on_progress.as_deref_mut() {
                progress(state.count, &rel);
            }
        } else {
            tally_skip(state.stats.as_deref_mut(), &rel);
        }
    }
}

/// Whether any matcher whose folder holds `full` ignores it, matched relative to that folder.
fn is_ignored(full: &Path, is_dir: bool, matchers: &[Scoped]) -> bool {
    matchers.iter().any(|scoped| {
        let (dir, ignores): (&Path, &dyn Fn(&str) -> bool) = match scoped {
            Scoped::Default(dir, ig) => (dir, &|rel| ig.ignores(rel)),
            Scoped::Rules(dir, rules) => (dir, &|rel| rules.ignores(rel)),
        };
        relative_path(dir, full).is_some_and(|rel| ignores(&if is_dir { format!("{rel}/") } else { rel }))
    })
}
