//! `is_swift_std_name_kept`: is a standard-library method name on an untyped Swift receiver the project's own?

use super::swift_decl_of::swift_decl_of;
use crate::swift::labels::swift_call_fits_labels;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;

/// Whether a Swift member `n` whose name is a standard-library method's is kept for a call on a receiver that does not
/// name its owner (fork `isSwiftStdNameKept`, name-matcher.ts:7613-7623): `n`'s owner is an outside type the project
/// only extends (`extension Array { func sorted(limit:) }`, `swift_decl_of` finds no project type of that name), the
/// first `.name` access from the call's position is followed by `(` (a trailing-closure call does not take a later
/// call's labels), and the call's argument labels fit `n`'s parameters (`swift_call_fits_labels`). `xs.sorted()` on an
/// `[Int]` is the standard library's, and arguments that cannot be read keep nothing.
pub(crate) fn is_swift_std_name_kept(n: &Node, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    if n.language != Language::Swift {
        return false;
    }
    let Some(owner) = n
        .qualified_name
        .rfind("::")
        .filter(|&cut| cut > 0)
        .and_then(|cut| n.qualified_name[..cut].split("::").flat_map(|s| s.split('.')).last())
    else {
        return false;
    };
    if swift_decl_of(owner, ctx).1 {
        return false;
    }
    let Some(file) = ctx.read_file(&r.file_path) else {
        return false;
    };
    let window: Vec<&str> = file
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .skip((r.line as usize).saturating_sub(1))
        .take(12)
        .collect();
    let text = window.join("\n");
    // The column is a byte offset here, moved back to a character boundary as `paren_list_after` reads it.
    let mut from = (r.column as usize).min(text.len());
    while !text.is_char_boundary(from) {
        from -= 1;
    }
    access_opens_call(&text[from..], &n.name) && swift_call_fits_labels(r, n, ctx) == Some(true)
}

/// Whether the first `.` + optional whitespace + `name` in `text` that no word character or `$` follows is itself
/// followed by optional whitespace and `(` (fork `\.\s*NAME(?![\w$])` then `^\s*\(`, scanned rather than compiled
/// from the name).
fn access_opens_call(text: &str, name: &str) -> bool {
    for (dot, _) in text.match_indices('.') {
        let after = text[dot + 1..].trim_start();
        let Some(rest) = after.strip_prefix(name) else {
            continue;
        };
        if rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$') {
            continue;
        }
        return rest.trim_start().starts_with('(');
    }
    false
}
