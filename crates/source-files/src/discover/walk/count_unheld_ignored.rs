//! `count_unheld_ignored`: add the ignored paths a scan leaves out, once the files it holds after all are taken off,
//! to the ignored counts and their code and data split.

use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::discover::{ignored_is_code, is_index_folder, ScanSkipStats};

/// Adds the `pruned` entries (root-relative; a folder ends in `/`) the index does not hold to `stats.ignored_paths`,
/// each also to `ignored_code` or `ignored_data` by `ignored_is_code`; `by_default` says whether a built-in default
/// pattern matches a pruned folder. A pruned path in `held` counts nothing. A pruned folder that leads to a held file
/// is not left out whole, so it counts nothing itself: its entries are counted instead, each held file as 0, each
/// folder leading to one the same way, and anything else as 1. Symlinks are followed, each real folder once; broken
/// ones, `.git` and the index folders `folder` names count nothing.
pub(in crate::discover) fn count_unheld_ignored(
    root: &Path,
    pruned: &BTreeSet<String>,
    held: &HashSet<String>,
    folder: &str,
    by_default: &dyn Fn(&str) -> bool,
    stats: &mut ScanSkipStats,
) {
    if pruned.is_empty() {
        return;
    }
    let leading: HashSet<&str> =
        held.iter().flat_map(|path| path.match_indices('/').map(move |(at, _)| &path[..=at])).collect();
    let mut count = Count { root, held, leading, folder, visited: HashSet::new(), stats };
    for rel in pruned {
        count.entry(rel, rel.ends_with('/') && by_default(rel));
    }
}

struct Count<'a> {
    root: &'a Path,
    held: &'a HashSet<String>,
    /// Every folder (trailing `/`) on the way to a held file.
    leading: HashSet<&'a str>,
    /// Names the index folders never entered.
    folder: &'a str,
    visited: HashSet<PathBuf>,
    stats: &'a mut ScanSkipStats,
}

impl Count<'_> {
    /// One path: nothing when held, its entries when it leads to a held file, else one on the side
    /// `ignored_is_code` gives it. `by_default` is the top pruned folder's flag, passed down unchanged: a sub-folder
    /// of a re-admitted folder takes the pruned ancestor's side.
    fn entry(&mut self, rel: &str, by_default: bool) {
        if !self.leading.contains(rel) {
            if !self.held.contains(rel) {
                self.stats.ignored_paths += 1;
                if ignored_is_code(rel, by_default) {
                    self.stats.ignored_code += 1;
                } else {
                    self.stats.ignored_data += 1;
                }
            }
            return;
        }
        let dir = self.root.join(rel);
        let Ok(real) = fs::canonicalize(&dir) else {
            return;
        };
        if !self.visited.insert(real) {
            return;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name == ".git" || is_index_folder(&name, self.folder) {
                continue;
            }
            // Symlinks are followed: a broken one is skipped.
            let Ok(metadata) = fs::metadata(entry.path()) else {
                continue;
            };
            let slash = if metadata.is_dir() { "/" } else { "" };
            self.entry(&format!("{rel}{name}{slash}"), by_default);
        }
    }
}
