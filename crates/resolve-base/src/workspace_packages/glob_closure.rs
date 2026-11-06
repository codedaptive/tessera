//! `glob_closure`: step over the `**` segments that can match no folder at all.

use std::collections::BTreeSet;

use super::glob_segment::GlobSegment;

/// `states` plus the state after every `**` that may match nothing, followed through consecutive `**` segments.
pub(super) fn glob_closure(glob: &[GlobSegment], mut states: BTreeSet<usize>) -> BTreeSet<usize> {
    for start in states.clone() {
        let mut j = start;
        while glob.get(j).is_some_and(|s| s.globstar) {
            states.insert(j + 1);
            j += 1;
        }
    }
    states
}
