//! `tally_skip`: add one rejected file to an optional caller-owned extension tally.

use crate::extract::discover::ScanSkipStats;

/// Uses Node's `path.extname` rules, not the language lookup's whole-path last-dot rule.
pub(in crate::extract::discover) fn tally_skip(stats: Option<&mut ScanSkipStats>, rel: &str) {
    let Some(stats) = stats else {
        return;
    };
    let name = rel.trim_end_matches('/').rsplit('/').next().unwrap_or_default();
    let Some(dot) = name.rfind('.') else {
        return;
    };
    if dot == 0 || name == ".." {
        return;
    }
    *stats.unsupported_by_extension.entry(name[dot..].to_lowercase()).or_default() += 1;
}
