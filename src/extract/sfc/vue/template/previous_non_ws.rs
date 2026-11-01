//! `previous_non_ws`: the fork's `previousNonWs` (`src/extraction/vue-template-calls.ts`).

use super::super::super::super::js::is_js_space;

/// The offset of the last non-whitespace unit before `i` in `s` (a `js_view`), not before `floor`; None when there
/// is none (the fork's `floor - 1`).
pub(crate) fn previous_non_ws(s: &[u8], i: usize, floor: usize) -> Option<usize> {
    (floor..i).rev().find(|&k| !is_js_space(s[k]))
}
