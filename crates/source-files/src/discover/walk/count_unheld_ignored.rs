//! `count_unheld_ignored`: how many ignored paths a scan leaves out, once the files it holds after all are taken off.

use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::discover::is_index_folder;

/// The number of `pruned` entries (root-relative; a folder ends in `/`) the index does not hold. A pruned path in
/// `held` counts nothing. A pruned folder that leads to a held file is not left out whole, so it counts nothing
/// itself: its entries are counted instead, each held file as 0, each folder leading to one the same way, and
/// anything else as 1. Symlinks are followed, each real folder once; broken ones, `.git` and the index folders
/// `folder` names count nothing.
pub(in crate::discover) fn count_unheld_ignored(
    root: &Path,
    pruned: &BTreeSet<String>,
    held: &HashSet<String>,
    folder: &str,
) -> usize {
    if pruned.is_empty() {
        return 0;
    }
    let leading: HashSet<&str> =
        held.iter().flat_map(|path| path.match_indices('/').map(move |(at, _)| &path[..=at])).collect();
    let mut count = Count { root, held, leading, folder, visited: HashSet::new() };
    pruned.iter().map(|entry| count.entry(entry)).sum()
}

struct Count<'a> {
    root: &'a Path,
    held: &'a HashSet<String>,
    /// Every folder (trailing `/`) on the way to a held file.
    leading: HashSet<&'a str>,
    /// Names the index folders never entered.
    folder: &'a str,
    visited: HashSet<PathBuf>,
}

impl Count<'_> {
    /// One path: 0 when held, its entries' count when it leads to a held file, else 1.
    fn entry(&mut self, rel: &str) -> usize {
        if !self.leading.contains(rel) {
            return usize::from(!self.held.contains(rel));
        }
        let dir = self.root.join(rel);
        let Ok(real) = fs::canonicalize(&dir) else {
            return 0;
        };
        if !self.visited.insert(real) {
            return 0;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            return 0;
        };
        let mut sum = 0;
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
            sum += self.entry(&format!("{rel}{name}{slash}"));
        }
        sum
    }
}
