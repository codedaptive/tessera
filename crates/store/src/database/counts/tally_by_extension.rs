//! `tally_by_extension`: how many of the given files fall under each extension key.

use std::collections::BTreeMap;

use ::shared::FileRecord;

use super::extension_key::extension_key;

/// Each file's `extension_key`, counted; a file with no key is left out, so no entry is ever 0.
pub(in crate::database) fn tally_by_extension<'a>(
    files: impl IntoIterator<Item = &'a FileRecord>,
) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for key in files.into_iter().filter_map(|file| extension_key(&file.path)) {
        *counts.entry(key).or_insert(0) += 1;
    }
    counts
}
