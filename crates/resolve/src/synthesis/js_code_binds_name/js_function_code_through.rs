//! The function's lines from its first through a given line, comments blanked (4fdda779 name-matcher.ts:13946-13972).

use ::resolve_base::context::{file_lines, ResolutionContext};
use ::shared::Node;
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};

/// Lines `func.start_line` through `line` of `file_path` (or the function's last, when it ends sooner), joined with
/// `\n` and comments blanked; empty when `line` is before the function. Stripping keeps every line's length in bytes,
/// so the whole function is stripped and cut at that line's end, as the fork cuts it. The fork's per-context cache is
/// a cost saving, not behaviour, and is left out.
pub(super) fn js_function_code_through(
    func: &Node,
    file_path: &str,
    line: u32,
    ctx: &dyn ResolutionContext,
) -> String {
    let all = file_lines(ctx, file_path).unwrap_or_default();
    let first = (func.start_line as usize).saturating_sub(1);
    let lines = all
        .get(first..(func.end_line as usize).min(all.len()))
        .unwrap_or_default();
    let last =
        (line as i64).min(func.start_line as i64 - 1 + lines.len() as i64) - func.start_line as i64;
    if last < 0 {
        return String::new();
    }
    let code = strip_comments_for_regex(&lines.join("\n"), CommentLang::JavaScript);
    let end = lines[..=last as usize]
        .iter()
        .map(|l| l.len() + 1)
        .sum::<usize>()
        - 1;
    code[..end].to_string()
}
