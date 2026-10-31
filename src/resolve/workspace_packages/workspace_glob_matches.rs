//! `workspace_glob_matches`: does a negated workspace glob match a member directory?

use std::collections::BTreeSet;

use super::compile_glob::compile_glob;
use super::glob_closure::glob_closure;
use super::glob_step::glob_step;

/// Whether a negated glob's pattern (`**/example`, `examples/with-*`) matches the member directory `dir`.
pub(super) fn workspace_glob_matches(pattern: &str, dir: &str) -> bool {
    let norm = pattern.replace('\\', "/");
    let glob = compile_glob(norm.trim_end_matches('/'));
    let mut states = glob_closure(&glob, BTreeSet::from([0]));
    for name in dir.split('/').filter(|s| !s.is_empty() && *s != ".") {
        states = glob_step(&glob, &states, name, false);
        if states.is_empty() {
            return false;
        }
    }
    states.contains(&glob.len())
}
