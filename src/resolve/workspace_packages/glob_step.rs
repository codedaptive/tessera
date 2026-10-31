//! `glob_step`: the glob states a folder name leads to.

use std::collections::BTreeSet;

use super::glob_closure::glob_closure;
use super::glob_segment::GlobSegment;

/// Folders no wildcard matches: installed packages.
const SKIP_DIRS: [&str; 2] = ["node_modules", "bower_components"];
/// Folders a `**` doesn't descend into either, as pnpm's default ignores don't: their fixture packages are no members.
const GLOBSTAR_SKIP_DIRS: [&str; 2] = ["test", "tests"];

/// The states a folder named `name` leads to from `states`. `walking` skips what pnpm's walk skips: a wildcard never
/// matches a dot-folder or one of `SKIP_DIRS`, and a `**` none of `GLOBSTAR_SKIP_DIRS`; a folder a glob names
/// literally is always entered.
pub(super) fn glob_step(
    glob: &[GlobSegment],
    states: &BTreeSet<usize>,
    name: &str,
    walking: bool,
) -> BTreeSet<usize> {
    let hidden = walking && (name.starts_with('.') || SKIP_DIRS.contains(&name));
    let mut next = BTreeSet::new();
    for &i in states {
        let Some(seg) = glob.get(i) else { continue };
        if seg.globstar {
            if !hidden && !(walking && GLOBSTAR_SKIP_DIRS.contains(&name)) {
                next.insert(i);
            }
        } else if let Some(re) = &seg.re {
            if !hidden && re.is_match(name) {
                next.insert(i + 1);
            }
        } else if seg.text == name {
            next.insert(i + 1);
        }
    }
    glob_closure(glob, next)
}
