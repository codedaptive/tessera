//! cobol.ts:195-206 `groupEnd`: a group item's last line.

use super::{end_line_of, is_top_level, DataItem};
use ::extract_base::tree_sitter::WalkSource;

/// The last line of `item` and of the `later` items up to (not including) the first that closes it: a non-88 item
/// at its level or above, or a top-level one. 88-level conditions extend it; non-items (`None`) are skipped.
pub(crate) fn group_end(item: DataItem, later: &[Option<DataItem>], source: &WalkSource<'_>) -> u32 {
    let mut end = end_line_of(item.node, source);
    for next in later.iter().flatten() {
        if next.level != 88 && (next.level <= item.level || is_top_level(next.level)) {
            break;
        }
        end = end.max(end_line_of(next.node, source));
    }
    end
}
