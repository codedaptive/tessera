//! `rust_call_shape`: the Rust half of the fork's original-source `rustGoCallShape` guard.

use super::{rust_call_receiver_name, rust_tuple_receiver, RustCallShapeKind};
use ::resolve_base::cached_regex::cached_regex;
use ::resolve_base::context::file_lines;
use ::resolve_base::context::ResolutionContext;
use crate::rust::rust_byte_column;
use crate::rust::types::rust_captures;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;
use regex::Regex;

fn matched_start(line: &str, at: &Regex) -> Option<usize> {
    at.captures(line)?.get(1).map(|m| m.start())
}

fn shape_at(line: &str, start: usize) -> RustCallShapeKind {
    let before = &line[..start];
    if before.trim_end().ends_with("::") {
        return RustCallShapeKind::Path;
    }
    if !before.trim_end().ends_with('.') {
        return RustCallShapeKind::Bare;
    }
    let receiver = rust_captures(r"\?\s*\.\s*$", before)
        .map_or(before, |m| &before[..before.len() - m[0].len()]);
    // Removing `? .` preserves preceding spaces; without a dot suffix they also end the tuple reading.
    RustCallShapeKind::Chained(
        if (receiver.ends_with(')') || receiver.trim_end().ends_with('.'))
            && rust_tuple_receiver(receiver)
        {
            "()".to_string()
        } else {
            rust_call_receiver_name(receiver)
        },
    )
}

fn continuation(lines: &[String], head: usize, at: &Regex) -> Option<RustCallShapeKind> {
    // The extractor locates later chain links at their head; inspect at most the fork's next twenty lines.
    for line in lines.iter().skip(head + 1).take(20) {
        if !line.trim_start().starts_with('.') {
            continue;
        }
        let Some(start) = matched_start(line, at) else {
            continue;
        };
        if line[..start].trim() == "." {
            return Some(RustCallShapeKind::Chained(rust_call_receiver_name(
                lines[head].trim_end().trim_end_matches(['?', ';']),
            )));
        }
        return Some(shape_at(line, start));
    }
    None
}

/// Only plain Rust call names need a shared-shape guard. Graph columns stay UTF-16; this reader alone converts the
/// original line's column to a byte boundary, before slicing. Missing source or an unlocated call adds no constraint.
pub(crate) fn rust_call_shape(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<RustCallShapeKind> {
    if r.language != Language::Rust || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) {
        return None;
    }
    rust_captures(r"^[A-Za-z_][A-Za-z0-9_]*$", &r.reference_name)?;
    let lines = file_lines(ctx, &r.file_path)?;
    let head = usize::try_from(r.line).ok()?.checked_sub(1)?;
    let line = lines.get(head)?;
    let at = cached_regex(&format!(
        r"(?:^|[^A-Za-z0-9_$])({})\s*(?:\(|::<|!)",
        regex::escape(&r.reference_name)
    ))?;
    let column = rust_byte_column(line, r.column);
    let start = if line[column..].starts_with(&r.reference_name) {
        Some(column)
    } else {
        matched_start(line, &at)
    };
    match start {
        Some(start) => Some(shape_at(line, start)),
        None => continuation(&lines, head, &at),
    }
}
