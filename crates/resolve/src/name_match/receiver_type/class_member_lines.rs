//! `class_member_lines`: the lines of a class body that declare its members.

use std::sync::OnceLock;

use regex::Regex;

use ::resolve_base::context::file_lines;
use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

/// A string or character literal, `//` comment, or one-line `/* … */` comment.
fn literal() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#""(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'"#).expect("valid regex"))
}

fn block_comment() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"/\*.*?\*/").expect("valid regex"))
}

/// The class's own member-declaration lines, each with the brace depth it starts at (fork `classMemberLines`): the
/// header (depth 0, a primary constructor's parameters) and the body (depth 1), with string contents emptied to `""`
/// and comments dropped; method, accessor and indexer bodies and nested types are deeper and left out, as are blank
/// lines.
pub(crate) fn class_member_lines(cls: &Node, ctx: &dyn ResolutionContext) -> Vec<(String, u32)> {
    let lines = file_lines(ctx, &cls.file_path).unwrap_or_default();
    let mut out = Vec::new();
    let mut depth: u32 = 0;
    let mut in_comment = false;
    for line in cls.start_line..=cls.end_line {
        let mut raw = lines
            .get(line as usize - 1)
            .map(String::as_str)
            .unwrap_or("");
        if in_comment {
            let Some(close) = raw.find("*/") else {
                continue;
            };
            raw = &raw[close + 2..];
            in_comment = false;
        }
        let text = literal().replace_all(raw, "\"\"");
        let text = block_comment().replace_all(&text, " ");
        let mut text = match text.find("//") {
            Some(at) => text[..at].to_string(),
            None => text.into_owned(),
        };
        if let Some(open) = text.find("/*") {
            text.truncate(open);
            in_comment = true;
        }
        if depth <= 1 && !text.trim().is_empty() {
            out.push((text.clone(), depth));
        }
        for ch in text.chars() {
            match ch {
                '{' => depth += 1,
                '}' => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
    }
    out
}
