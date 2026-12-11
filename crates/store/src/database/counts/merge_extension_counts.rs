//! `merge_extension_counts`: adds one by-extension map into another.

use std::collections::BTreeMap;

/// Adds each of `from`'s counts to `into`'s count under the same key, inserting keys `into` lacks.
pub(in crate::database) fn merge_extension_counts(into: &mut BTreeMap<String, usize>, from: BTreeMap<String, usize>) {
    for (key, count) in from {
        *into.entry(key).or_insert(0) += count;
    }
}
