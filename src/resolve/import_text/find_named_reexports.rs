//! `find_named_reexports`: `export { ... } from '...'` statements.

use super::boundary_before::boundary_before;
use super::clean_specifier_list::clean_specifier_list;
use super::is_id_continue::is_id_continue;
use super::parse_braced_list::parse_braced_list;
use super::parse_from_clause::parse_from_clause;
use super::parse_specifier::parse_specifier;
use super::skip_whitespace::skip_whitespace;
use super::split_specifier_list::split_specifier_list;
use crate::resolve::types::ReExport;

/// The position of the `{` after `export`, whitespace and an optional `type` modifier (itself followed by optional
/// whitespace), or `None`.
fn list_start(s: &str, export_end: usize) -> Option<usize> {
    let at = skip_whitespace(s, export_end);
    match s[at..].strip_prefix("type") {
        Some(rest) if !rest.chars().next().is_some_and(is_id_continue) => {
            Some(skip_whitespace(s, s.len() - rest.len()))
        }
        _ => Some(at),
    }
}

/// `export [type] { a, b as c } from '...'`, with the `type` modifier on the list or on an item (`{ type a }`). Each
/// item is a re-export named by its local name. The list is cleaned of comments again: the file-wide pass can lose its
/// place (a JSX `Don't`, a regex literal holding a quote) and leave one in the list. Expects comment-free text.
pub(super) fn find_named_reexports(cleaned: &str) -> Vec<ReExport> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(offset) = cleaned[from..].find("export") {
        let at = from + offset;
        from = at + "export".len();
        if cleaned[from..].chars().next().is_some_and(is_id_continue)
            || !boundary_before(cleaned, at)
        {
            continue;
        }
        let Some(open) = list_start(cleaned, from) else {
            continue;
        };
        let Some((inner, after_list)) = parse_braced_list(cleaned, open) else {
            continue;
        };
        let Some((source, end)) = parse_from_clause(cleaned, skip_whitespace(cleaned, after_list))
        else {
            continue;
        };
        for item in split_specifier_list(&clean_specifier_list(inner)) {
            if let Some(spec) = parse_specifier(item) {
                out.push(ReExport::Named {
                    exported_name: spec.local,
                    original_name: spec.imported,
                    source: source.clone(),
                });
            }
        }
        from = end;
    }
    out
}
