//! `blank_razor_comments`: the fork's `blankRazorComments` in `src/extraction/razor-script.ts`.

use super::blank_span::blank_span;
use crate::extract::js::js_view;

/// Blank closed Razor comments before searching for scripts, so commented-out scripts are skipped; an unclosed
/// comment stops the scan without blanking that comment.
pub(crate) fn blank_razor_comments(units: &[u16]) -> Vec<u16> {
    let s = js_view(units);
    let mut out = units.to_vec();
    let mut i = 0;
    while let Some(at) = s[i..].windows(2).position(|w| w == b"@*").map(|at| i + at) {
        let Some(end) = s[at + 2..]
            .windows(2)
            .position(|w| w == b"*@")
            .map(|end| at + 2 + end)
        else {
            break;
        };
        blank_span(&mut out, at, end + 2);
        i = end + 2;
    }
    out
}
