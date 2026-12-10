//! `is_rust_included_item`: is a candidate an item of a file the reference's file pastes in with `include!`?

use std::sync::Arc;

use crate::rust::modules::is_rust_module_item_kind;
use crate::rust::modules::rust_ref_offset;
use crate::rust::rust_lines_of;
use crate::rust::uses::rust_block_at;
use crate::rust::uses::rust_uses_of;
use crate::rust::RustCx;
use ::resolve_base::paths::normalize_path;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;

const INCLUDE: &str = "include!(";

/// The byte column and string literal of each `include!("…")` on `line`. An argument that is not one plain literal
/// (`include!(concat!(…))`, `include!(env!(…))`) names no file the line can tell.
fn included_paths(line: &str) -> impl Iterator<Item = (usize, &str)> {
    line.match_indices(INCLUDE).filter_map(move |(at, _)| {
        let before = line[..at].bytes().next_back();
        if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_') {
            return None;
        }
        let rest = line[at + INCLUDE.len()..].trim_start().strip_prefix('"')?;
        let end = rest.find('"')?;
        rest[end + 1..].trim_start().starts_with(')').then(|| (at, &rest[..end]))
    })
}

/// Each file `file_path` pastes in with `include!("…")`, normalized (the literal is relative to the including file's
/// directory), with the inline module the `include!` sits in (`None` for the file's top level), read once per memo.
/// A `//` comment line includes nothing.
fn rust_includes_of(file_path: &str, cx: RustCx) -> Arc<Vec<(String, Option<usize>)>> {
    if let Some(hit) = cx.memo.includes.get(file_path) {
        return hit;
    }
    let uses = rust_uses_of(file_path, cx);
    let includes = rust_lines_of(file_path, cx).map_or_else(Vec::new, |lines| {
        lines
            .iter()
            .enumerate()
            .filter(|(_, l)| !l.trim_start().starts_with("//"))
            .flat_map(|(i, l)| included_paths(l).map(move |(at, p)| (i, at, p)))
            .map(|(i, at, p)| {
                let offset = uses.line_starts.get(i).copied().unwrap_or(0) + at;
                // `<file>/..` is the file's directory once normalized, at the root too.
                (normalize_path(&format!("{file_path}/../{p}")), rust_block_at(&uses.blocks, offset))
            })
            .collect()
    });
    cx.memo.includes.put(file_path.to_string(), Arc::new(includes))
}

/// Whether `candidate` is a Rust module-level item named `r`'s name, declared in a file that `r`'s file pastes in with
/// `include!("…")` in the same inline module as `r`. Rust's `include!` puts the file's text into the module it is
/// written in, so its items are that module's own: an `include!` inside `mod inner { … }` gives `inner` its items, not
/// the file's module. Only inline `mod` blocks are told apart: an `include!` in a function body counts as its module's.
pub(crate) fn is_rust_included_item(candidate: &Node, r: &UnresolvedRef, cx: RustCx) -> bool {
    if candidate.language != Language::Rust
        || candidate.qualified_name != r.reference_name
        || !is_rust_module_item_kind(candidate.kind)
    {
        return false;
    }
    let block = rust_block_at(&rust_uses_of(&r.file_path, cx).blocks, rust_ref_offset(r, cx));
    rust_includes_of(&r.file_path, cx)
        .iter()
        .any(|(path, at)| *path == candidate.file_path && *at == block)
}
