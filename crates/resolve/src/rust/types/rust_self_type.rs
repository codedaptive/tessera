//! `rust_self_type`: the implementing type or trait named by Self at a source site.

use super::{rust_captures, rust_path_head};
use crate::rust::rust_lines_of;
use crate::rust::scope::parse_rust_impl_header;
use crate::rust::scope::rust_impl_line_at;
use crate::rust::RustCx;
use ::resolve_base::types::UnresolvedRef;

/// Name, written path root, implemented trait and whether this is a trait's own body.
pub(crate) fn rust_self_type(
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<(String, Vec<String>, Option<String>, bool)> {
    let line = usize::try_from(rust_impl_line_at(&r.file_path, r.line, cx))
        .ok()?
        .checked_sub(1)?;
    let lines = rust_lines_of(&r.file_path, cx)?;
    let mut text = String::new();
    for l in lines.iter().skip(line).take(8) {
        text.push_str(l.split("//").next().unwrap_or_default());
        text.push(' ');
        if text.contains('{') {
            break;
        }
    }
    if let Some(m) = rust_captures(
        r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?trait\s+([A-Za-z_]\w*)",
        &text,
    ) {
        return Some((m[1].clone(), vec![], None, true));
    }
    let header = parse_rust_impl_header(&text);
    let m = if header.is_some() {
        rust_captures(
            r"\sfor\s+(?:&\s*(?:'\w+\s+)?(?:mut\s+)?)?((?:[A-Za-z_]\w*\s*::\s*)*[A-Za-z_]\w*)",
            &text,
        )?
    } else {
        rust_captures(
            r"\bimpl\b\s*(?:<(?:[^<>]|<[^<>]*>)*>)?\s*((?:[A-Za-z_]\w*\s*::\s*)*[A-Za-z_]\w*)",
            &text,
        )?
    };
    let (path, name, _) = rust_path_head(&m[1])?;
    Some((
        name,
        path.first().cloned().into_iter().collect(),
        header.map(|h| h.trait_name).filter(|s| !s.is_empty()),
        false,
    ))
}
