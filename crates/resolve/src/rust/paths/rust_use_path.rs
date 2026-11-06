//! `rust_use_path`: the innermost written use binding, including outside dependencies.

use std::sync::LazyLock;

use crate::rust::scopes::split_rust_top_level;
use crate::rust::types::rust_captures;
use crate::rust::scope::rust_scopes_of;
use crate::rust::scopes::rust_inner_block_at;
use crate::rust::RustCx;

// Reuse the compiled regex to avoid per-lookup compilation; a compile error yields no path.
// Cap each matched use tree at 2000 characters to bound per-statement parsing work.
static USE_PATH: LazyLock<Result<regex::Regex, regex::Error>> =
    LazyLock::new(|| regex::Regex::new(r"(?:^|[;{}\s])use\s+([^;]{1,2000});"));

fn expand(tree: &str, prefix: &[String], name: &str) -> Option<Vec<String>> {
    let text = tree.trim().trim_start_matches("::");
    if let Some(open) = text.find('{') {
        let inner = text.get(open + 1..text.len().checked_sub(1)?)?;
        let mut head = prefix.to_vec();
        head.extend(
            text[..open]
                .trim()
                .trim_end_matches("::")
                .split("::")
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from),
        );
        return split_rust_top_level(inner, b',')
            .into_iter()
            .find_map(|t| expand(t, &head, name));
    }
    let m = rust_captures(
        r"^((?:[A-Za-z_]\w*\s*::\s*)*)([A-Za-z_]\w*|\*)(?:\s+as\s+([A-Za-z_]\w*))?$",
        text,
    )?;
    if m[2] == "*" || m[3] == "_" {
        return None;
    }
    let mut path = prefix.to_vec();
    path.extend(
        m[1].split("::")
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from),
    );
    if m[2] != "self" {
        path.push(m[2].clone());
    }
    let bound = if m[3].is_empty() { path.last()? } else { &m[3] };
    (bound == name).then_some(path)
}

/// Written use paths as in the fork's `rustUsePath`: a function-local use shadows the outer one.
pub(crate) fn rust_use_path(
    name: &str,
    file: &str,
    at: Option<usize>,
    cx: RustCx,
) -> Option<Vec<String>> {
    let scopes = rust_scopes_of(file, cx)?;
    let re = USE_PATH.as_ref().ok()?;
    let mut best = None;
    let mut best_open = None;
    for m in re.captures_iter(&scopes.code) {
        let whole = m.get(0)?;
        let block = rust_inner_block_at(&scopes, whole.start());
        let visible = match (at, block) {
            (None, b) => b.is_none(),
            (Some(at), Some((open, close))) => at > open && at < close,
            (Some(_), None) => true,
        };
        // Only a deeper block replaces a binding; the first in one scope preserves discovery order.
        if !visible || (best.is_some() && block.map(|b| b.0) <= best_open) {
            continue;
        }
        if let Some(path) = expand(m.get(1)?.as_str(), &[], name) {
            best = Some(path);
            best_open = block.map(|b| b.0);
        }
    }
    best
}
