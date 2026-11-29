//! `mention_batches`: names split into batches whose mention pattern fits the per-search byte budget,
//! `mention_pattern_bytes()` (fork orphans.ts `mentionBatches`).

use super::escape_name::escape_name;
use super::mention_pattern::mention_pattern;

/// `names`, in order, split into batches whose `mention_pattern` takes at most `max_bytes` UTF-8 bytes. Each name is
/// costed as its escaped bytes plus one `|` separator, so a batch's pattern is a byte under its count. A name too
/// long for any batch still gets one of its own, so no batch is empty; `search_once` refuses to search a name whose
/// pattern alone is over budget.
pub fn mention_batches(names: &[String], max_bytes: usize) -> Vec<Vec<String>> {
    let overhead = mention_pattern(&[]).len();
    let mut batches = Vec::new();
    let mut current: Vec<String> = Vec::new();
    let mut bytes = overhead;
    for name in names {
        let cost = escape_name(name).len() + 1;
        if !current.is_empty() && bytes + cost > max_bytes {
            batches.push(std::mem::take(&mut current));
            bytes = overhead;
        }
        current.push(name.clone());
        bytes += cost;
    }
    if !current.is_empty() {
        batches.push(current);
    }
    batches
}
