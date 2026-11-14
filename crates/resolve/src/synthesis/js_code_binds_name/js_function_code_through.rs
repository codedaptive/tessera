//! The function's lines from its first through a given line, comments blanked (4fdda779 name-matcher.ts:13948-13975).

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
    let index = |n: u32| usize::try_from(n).unwrap_or(usize::MAX);
    let start = index(func.start_line);
    let all = file_lines(ctx, file_path).unwrap_or_default();
    let lines = all
        .get(start.saturating_sub(1)..index(func.end_line).min(all.len()))
        .unwrap_or_default();
    // The fork's `min(line, startLine - 1 + lines) - startLine` is negative, giving nothing, exactly when `line` is
    // before the function or the function has no lines.
    let line = index(line);
    if line < start || lines.is_empty() {
        return String::new();
    }
    let last = (line - start).min(lines.len() - 1);
    let code = strip_comments_for_regex(&lines.join("\n"), CommentLang::JavaScript);
    let end = lines[..=last].iter().map(|l| l.len() + 1).sum::<usize>() - 1;
    code[..end].to_string()
}
