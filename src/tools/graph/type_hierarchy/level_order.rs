//! The order of the entries within one hierarchy level, and the string comparison it uses.

use std::cmp::Ordering;

use super::hierarchy_entry::HierarchyEntry;
use super::hierarchy_relation::HierarchyRelation;

/// ASCII space, punctuation and symbols in ICU root collation order (read from Node's `localeCompare`).
const ICU_PUNCTUATION: &str = " _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$";

/// The fork's `localeCompare` (ICU root collation) on printable ASCII: compared first ignoring case, with space,
/// punctuation and symbols (in ICU's order) before digits and digits before letters; on a tie, lowercase before
/// uppercase at the first difference, then byte order. Control and non-ASCII characters compare by code point
/// after letters, which can differ from ICU.
pub(super) fn locale_compare(a: &str, b: &str) -> Ordering {
    let primary = |c: char| -> (u8, u32) {
        match c {
            '0'..='9' => (1, c as u32),
            'a'..='z' | 'A'..='Z' => (2, c.to_ascii_lowercase() as u32),
            c => match ICU_PUNCTUATION.find(c) {
                Some(rank) => (0, rank as u32),
                None => (3, c as u32),
            },
        }
    };
    let by_primary = a.chars().map(primary).cmp(b.chars().map(primary));
    let tertiary = || {
        let case = |c: char| u8::from(c.is_ascii_uppercase());
        a.chars().map(case).cmp(b.chars().map(case))
    };
    by_primary.then_with(tertiary).then_with(|| a.cmp(b))
}

/// Sort one level: `extends` before `implements`, then by name, file path (both as `locale_compare`) and start
/// line. Never by read order: two runs against the same index must draw the same tree.
pub(super) fn sort_level(level: &mut [HierarchyEntry]) {
    let rank = |e: &HierarchyEntry| u8::from(e.relation == HierarchyRelation::Implements);
    level.sort_by(|a, b| {
        rank(a)
            .cmp(&rank(b))
            .then_with(|| locale_compare(&a.node.name, &b.node.name))
            .then_with(|| locale_compare(&a.node.file_path, &b.node.file_path))
            .then_with(|| a.node.start_line.cmp(&b.node.start_line))
    });
}
