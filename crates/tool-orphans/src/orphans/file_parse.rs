//! `file_parse`: a Rust or Swift file's parse, made once per run (fork orphans.ts `fileParse`).

use super::file_text::file_text;
use super::run_state::RunState;
use crate::parse::{parse_rust, parse_swift, FileParse};
use std::rc::Rc;

/// The parse of the Rust or Swift file at `path`, one per file; `None` when `language` is neither or has no added
/// symbol in this run, the grammar cannot be set, the file cannot be read or the parse misses its budget. The callers'
/// fallback for `None`: the line walk for the attribute rules; for a Swift protocol or type path, no proof.
pub(super) fn file_parse(st: &mut RunState<'_>, language: &str, path: &str) -> Option<Rc<FileParse>> {
    if !st.parsed_languages.iter().any(|parsed| parsed == language) {
        return None;
    }
    if let Some(parse) = st.parses.get(path) {
        return parse.clone();
    }
    let parse = file_text(st, path)
        .and_then(|text| if language == "rust" { parse_rust(&text) } else { parse_swift(&text) })
        .map(Rc::new);
    st.parses.insert(path.to_string(), parse.clone());
    parse
}
