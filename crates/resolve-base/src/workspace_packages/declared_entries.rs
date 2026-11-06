//! `declared_entries`: the targets a package's manifest declares for a subpath.

use super::exported_targets::exported_targets;
use super::package_entries::PackageEntries;

/// The targets declared for `subpath` (`""` or `/widgets`), best first: its `exports` entry, then, for the package
/// root, its `main`-style fields, without repeats.
pub(super) fn declared_entries(entries: Option<&PackageEntries>, subpath: &str) -> Vec<String> {
    let Some(entries) = entries else {
        return Vec::new();
    };
    let mut out = entries
        .exports
        .as_deref()
        .map_or_else(Vec::new, |e| exported_targets(e, &format!(".{subpath}")));
    if subpath.is_empty() {
        for target in entries.main.iter().flatten() {
            if !out.contains(target) {
                out.push(target.clone());
            }
        }
    }
    out
}
