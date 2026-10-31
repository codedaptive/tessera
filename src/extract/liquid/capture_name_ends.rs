//! `capture_name_ends`: the lookahead `(?=\s|-?%\}|$)` that ends the fork's capture-name pattern.

use super::super::js::is_js_space;
use super::TagOccurrence;

/// Whether the `{% capture %}` match `occurrence` in `view` ends where the fork's pattern lets a name end: at the end
/// of the text it was matched in, or before JavaScript whitespace, `%}` or `-%}`. The regex crate has no lookahead,
/// so the match is made without it and checked here; the check is exact, as a name that fails it cannot match
/// shorter (the unit after a shorter `\w+` is a word unit, which none of the three accepts).
pub(crate) fn capture_name_ends(view: &[u8], occurrence: &TagOccurrence) -> bool {
    let end = occurrence.index + occurrence.len;
    if end >= occurrence.text_end {
        return true;
    }
    let rest = &view[end..occurrence.text_end];
    is_js_space(rest[0]) || rest.starts_with(b"%}") || rest.starts_with(b"-%}")
}
