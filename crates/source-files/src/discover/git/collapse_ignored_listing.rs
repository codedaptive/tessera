//! `collapse_ignored_listing`: git's ignored listing reduced to the entries the directory walk would count.

use std::collections::BTreeSet;

use crate::discover::is_codegraph_data_dir;

/// `git ls-files -o -i --directory` names a folder no pattern matches beside the ignored entries inside it, which
/// the walk enters and counts one by one; so a folder entry (trailing `/`) with another entry beneath it is dropped.
/// Entries with a `.git` or index-folder component are dropped (never entered, never counted); duplicates collapse.
pub(in crate::discover) fn collapse_ignored_listing<'a>(entries: impl IntoIterator<Item = &'a str>) -> BTreeSet<String> {
    let listed: Vec<&str> = entries
        .into_iter()
        .filter(|entry| !entry.split('/').any(|part| part == ".git" || is_codegraph_data_dir(part)))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    // Sorted, every path that starts with `entry` comes directly after it, so only the next one needs checking.
    listed
        .iter()
        .enumerate()
        .filter(|(at, entry)| !entry.ends_with('/') || !listed.get(at + 1).is_some_and(|next| next.starts_with(**entry)))
        .map(|(_, entry)| (*entry).to_owned())
        .collect()
}
