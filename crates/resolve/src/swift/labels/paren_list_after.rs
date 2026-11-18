//! `paren_list_after`: the parenthesised list that follows a name in a file.

use ::resolve_base::context::ResolutionContext;

use crate::cached_regex::cached_regex;

/// The `( … )` that follows `name` in `text`, from byte `column` on, without its parentheses (fork `cppParenListIn`):
/// `name`, an optional generic argument list, then `(`; `None` when no such `(` or it never closes.
fn paren_list_in(text: &str, column: usize, name: &str) -> Option<String> {
    let mut from = column.min(text.len());
    while !text.is_char_boundary(from) {
        from -= 1;
    }
    // Built from the name, compiled once per pattern through `cached_regex`.
    let pattern = format!(r"(?-u:\b){}\s*(?:<[^<>()]*>)?\s*\(", regex::escape(name));
    let at = cached_regex(&pattern)?.find(&text[from..])?;
    let open = from + at.end() - 1;
    let mut depth = 0usize;
    for (i, ch) in text[open..].char_indices() {
        if ch == '(' {
            depth += 1;
        } else if ch == ')' {
            depth -= 1;
            if depth == 0 {
                return Some(text[open + 1..open + i].to_string());
            }
        }
    }
    None
}

/// The balanced `( … )` after `name`, read from line `line` (1-based) at byte `column` of `file` over up to a dozen
/// lines, without its parentheses (fork `cppParenListAfter`); `None` when the file cannot be read or holds no such list.
pub(crate) fn paren_list_after(
    file: &str,
    line: u32,
    column: u32,
    name: &str,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let text = ctx.read_file(file)?;
    let start = (line as usize).saturating_sub(1);
    let window: Vec<&str> = text
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .skip(start)
        .take(12)
        .collect();
    paren_list_in(&window.join("\n"), column as usize, name)
}
