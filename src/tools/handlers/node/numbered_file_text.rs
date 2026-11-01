//! `numbered_file_text`: a file's text read like the Read tool.

use crate::tools::search::js_length;

/// The most UTF-16 units of a file read: the explore answer's proven-safe ceiling.
const CHAR_BUDGET: usize = 38_000;
/// The most lines a read gives without a `limit`, as Read.
const DEFAULT_LIMIT: usize = 2_000;

/// The source part of the fork's `handleFileView`: `content` split on `\n` as Read splits it (a final newline makes
/// a last empty line, numbered too), under `**<path>** — <n> lines, <symbols> symbol(s) · <deps>`, numbered
/// `<n>\t<line>` from `offset` (default 1), at most `limit` lines (default 2,000) and within 38,000 UTF-16 units
/// (always at least one line); a line saying the range shown follows when it is not the whole file. An offset past
/// the end has the fork's sentence.
pub fn numbered_file_text(
    path: &str,
    content: &str,
    symbols: usize,
    deps: &str,
    offset: Option<usize>,
    limit: Option<usize>,
) -> String {
    let file_lines: Vec<&str> = content.split('\n').collect();
    let total = file_lines.len();
    let offset = offset.unwrap_or(1).max(1);
    if offset > total {
        let s = if total == 1 { "" } else { "s" };
        return format!("**{path}** has {total} line{s} — offset {offset} is past the end. {deps}");
    }
    let max_lines = limit.unwrap_or(DEFAULT_LIMIT).max(1);
    let plural = if symbols == 1 { "" } else { "s" };
    let header = format!("**{path}** — {total} lines, {symbols} symbol{plural} · {deps}");
    let mut numbered: Vec<String> = Vec::new();
    let mut used = js_length(&header) + 8;
    for (i, line) in file_lines.iter().enumerate().skip(offset - 1) {
        if numbered.len() >= max_lines {
            break;
        }
        let numbered_line = format!("{}\t{line}", i + 1);
        let length = js_length(&numbered_line);
        if used + length + 1 > CHAR_BUDGET && !numbered.is_empty() {
            break;
        }
        numbered.push(numbered_line);
        used += length + 1;
    }
    let shown_end = offset - 1 + numbered.len();
    let complete = offset == 1 && shown_end >= total;
    let mut out = vec![header, String::new()];
    out.extend(numbered);
    if !complete {
        out.push(String::new());
        out.push(format!(
            "(lines {offset}–{shown_end} of {total} — pass `offset`/`limit` for another range, or `codegraph_node <symbol>` for one symbol in full)"
        ));
    }
    out.join("\n")
}
