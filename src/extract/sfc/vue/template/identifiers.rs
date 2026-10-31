//! `identifiers`: the fork's `text.match(IDENTIFIERS)` (`/[A-Za-z_$][\w$]*/g`, `src/extraction/vue-template-calls.ts`).

use super::{ident_end, is_ident_start};

/// Every identifier in `text` (a `js_view`), in order, as the global regex finds them: a run starting at an
/// identifier start and running over `[\w$]`. A digit does not start one, so `9x` gives `x`.
pub(crate) fn identifiers(text: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < text.len() {
        if is_ident_start(text.get(i)) {
            let end = ident_end(text, i, text.len());
            out.push(String::from_utf8_lossy(&text[i..end]).into_owned());
            i = end;
        } else {
            i += 1;
        }
    }
    out
}
