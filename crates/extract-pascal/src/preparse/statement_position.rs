//! `statement_position`: pascal-preparse.ts:836-842.

use super::chars::COLON;
use super::lower_slice::lower_slice;

/// The kind of statement position the token from `at` to `end` makes for what follows it: `Some(true)` for a case
/// label's `:`, `Some(false)` for `then`, `else` or `do`, `None` for anything else.
pub(crate) fn statement_position(s: &[u16], at: usize, end: usize) -> Option<bool> {
    let length = end - at;
    if length == 1 {
        return (s[at] == COLON).then_some(true);
    }
    if !(2..=4).contains(&length) {
        return None;
    }
    matches!(lower_slice(s, at, end).as_str(), "then" | "else" | "do").then_some(false)
}
