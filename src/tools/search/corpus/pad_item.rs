//! `pad_item`: one padding document.

/// The term every padding document holds: a space, which `fts_tokens` never emits (it separates), so no query term
/// and no `search_terms` row is ever this term.
const PAD_TERM: &str = " ";

/// The item id and tokens of padding document `index` (`pads_for` says why they exist). The id starts with a
/// control character, where a node id starts with its kind (`function:…`, `file:…`), so it does not name a node;
/// and since no query asks for `PAD_TERM`, the Kit never returns it.
pub(super) fn pad_item(index: i64) -> (String, Vec<String>) {
    (format!("\u{1}pad:{index}"), vec![PAD_TERM.to_string()])
}
