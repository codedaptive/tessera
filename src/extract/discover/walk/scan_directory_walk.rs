//! `scan_directory_walk`: discovery by walking the directory, for a root git does not list.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::extract::discover::collect_included_files;
use crate::extract::discover::GitignoreRules;
use crate::extract::discover::is_codegraph_data_dir;
use crate::extract::discover::optional_rules;
use crate::extract::discover::read_gitignore_patterns;
use crate::extract::discover::relative_path;
use crate::extract::discover::UniquePaths;
use crate::extract::discover::{build_default_ignore, DefaultIgnore, ScanConfig};
use crate::extract::is_source_file;

/// One ignore matcher and the folder its patterns are relative to.
enum Scoped {
    /// The root's defaults and root rules.
    Default(PathBuf, DefaultIgnore),
    /// The project's `exclude`, or a nested folder's own `.gitignore`.
    Rules(PathBuf, GitignoreRules),
}

/// The fork's `scanDirectoryWalk`: the source files below `root`, each folder's `.gitignore` applying to everything
/// below it (the root's is in `build_default_ignore`, with the defaults, so a negation there overrides one), plus the
/// project's `exclude` from the root; `.git` and index folders are never entered; symlinks are followed, each real
/// folder once. Then the files `include` forces in.
pub(in crate::extract::discover) fn scan_directory_walk(root: &Path, config: &ScanConfig) -> Vec<String> {
    let mut base = vec![Scoped::Default(root.to_path_buf(), build_default_ignore(root))];
    if let Some(exclude) = optional_rules(&config.exclude) {
        base.push(Scoped::Rules(root.to_path_buf(), exclude));
    }
    let mut files = UniquePaths::default();
    walk(root, root, config, &mut base, &mut HashSet::new(), &mut files);
    for file in collect_included_files(root, config) {
        files.insert(file);
    }
    files.order
}

fn walk(root: &Path, dir: &Path, config: &ScanConfig, active: &mut Vec<Scoped>, visited: &mut HashSet<PathBuf>, files: &mut UniquePaths) {
    let Ok(real) = fs::canonicalize(dir) else {
        return;
    };
    if !visited.insert(real) {
        return;
    }
    let pushed = dir != root && {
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
            if name == ".git" || is_codegraph_data_dir(&name) {
                continue;
            }
            let full = entry.path();
            // Symlinks are followed; a broken one is skipped.
            let Ok(metadata) = fs::metadata(&full) else {
                continue;
            };
            if metadata.is_dir() {
                if !is_ignored(&full, true, active) {
                    walk(root, &full, config, active, visited, files);
                }
            } else if metadata.is_file() && !is_ignored(&full, false, active) {
                let Some(rel) = relative_path(root, &full) else {
                    continue;
                };
                if is_source_file(&rel, Some(&config.overrides), Some(root)) {
                    files.insert(rel);
                }
            }
        }
    }
    if pushed {
        active.pop();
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
