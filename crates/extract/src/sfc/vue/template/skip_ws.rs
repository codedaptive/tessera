//! `skip_ws`: the `skipWs` helper of the fork's `scanExpression` (`src/extraction/vue-template-calls.ts`).

use super::super::super::super::js::is_js_space;

/// The first offset at or after `at` in `s` (a `js_view`) that is not whitespace, or `end`.
pub(crate) fn skip_ws(s: &[u8], mut at: usize, end: usize) -> usize {
    while at < end && is_js_space(s[at]) {
        at += 1;
    }
    at
}
