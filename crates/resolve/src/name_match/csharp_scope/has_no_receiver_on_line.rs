//! `has_no_receiver_on_line`: whether a bare reference has no receiver where it is written.

use super::remember::remember;
use crate::name_match::is_js_word_char;
use crate::name_match::ExactNameMemo;
use crate::rust::rust_byte_column;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;

/// The fork's `(?<![\w$])name\s*\(` on a lower-cased line: where `name` is first written as a call, not inside a
/// longer name.
fn called_at(line: &str, name: &str) -> Option<usize> {
    (0..line.len()).filter(|&at| line.is_char_boundary(at)).find(|&at| {
        let before = line[..at].chars().next_back();
        !before.is_some_and(is_js_word_char)
            && line[at..].strip_prefix(name).is_some_and(|rest| rest.trim_start().starts_with('('))
    })
}

/// Fork `readNoReceiverOnLine` (`name-matcher.ts:8839-8850`), on the file read through `memo`. Lower-casing is ASCII
/// only, so byte offsets in the lower-cased line are offsets in the line.
fn read_no_receiver_on_line(r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    let file = memo.file(ctx, &r.file_path);
    let Some(line) = r.line.checked_sub(1).and_then(|i| file.as_deref()?.lines.get(usize::try_from(i).ok()?)) else {
        return true;
    };
    let lower = line.to_ascii_lowercase();
    let name = r.reference_name.to_ascii_lowercase();
    let column = rust_byte_column(line, r.column);
    let written_at = |at: usize| lower.get(at..).is_some_and(|rest| rest.starts_with(&name));
    let start = if written_at(column) {
        Some(column)
    } else if column >= name.len() && written_at(column - name.len()) {
        Some(column - name.len())
    } else {
        called_at(&lower, &name)
    };
    // Not on its line at all: a link of a chain written across lines.
    start.is_some_and(|start| !line[..start].trim_end().ends_with('.'))
}

/// Fork `hasNoReceiverOnLine` (`name-matcher.ts:8828-8837`): whether `r` is receiver-less where it is written, name
/// case aside: the name is not preceded by a `.` on its line (true when the line cannot be read; false when the name
/// is not on it). Kept in `memo` per reference site, as the scope filters ask it once per candidate.
pub(super) fn has_no_receiver_on_line(r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    let site = (r.file_path.clone(), r.line, r.column, r.reference_name.clone());
    remember(&memo.csharp.no_receiver_lines, site, || read_no_receiver_on_line(r, ctx, memo))
}
