//! `file_lines`: a file's current lines, split once per run.

use super::file_text::file_text;
use super::run_state::RunState;
use regex::Regex;
use std::rc::Rc;
use std::sync::LazyLock;

/// A line break, `\n` or `\r\n`, as the fork splits on.
static LINE_BREAK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\r?\n").unwrap_or_else(|err| panic!("invalid line-break pattern: {err}")));

/// The lines of the file at `path` (index 0 is line 1); `None` when it cannot be read.
pub(super) fn file_lines(st: &mut RunState<'_>, path: &str) -> Option<Rc<[String]>> {
    if let Some(lines) = st.lines.get(path) {
        return lines.clone();
    }
    let lines: Option<Rc<[String]>> =
        file_text(st, path).map(|text| LINE_BREAK.split(&text).map(str::to_string).collect());
    st.lines.insert(path.to_string(), lines.clone());
    lines
}
