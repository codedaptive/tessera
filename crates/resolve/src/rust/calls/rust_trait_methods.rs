//! `rust_trait_methods`: a trait's declaration, then its supertraits' declarations.

use super::rust_trait_of;
use crate::rust::modules::rust_node_offset;
use crate::rust::scope::rust_scopes_of;
use crate::rust::scopes::split_rust_top_level;
use crate::rust::types::rust_captures;
use crate::rust::types::rust_path_head;
use crate::rust::types::rust_type_lookup;
use crate::rust::RustCx;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

pub(crate) fn rust_trait_methods(
    traits: &[Node],
    method: &str,
    r: &UnresolvedRef,
    cx: RustCx,
    depth: usize,
) -> Vec<Node> {
    let mut found = Vec::new();
    for t in traits {
        if let Some(own) = cx.ctx.get_nodes_by_name(method).into_iter().find(|m| {
            m.language == Language::Rust
                && m.kind == NodeKind::Method
                && rust_trait_of(m, cx).is_some_and(|n| n.id == t.id)
        }) {
            found.push(own);
            continue;
        }
        if depth >= 4 {
            continue;
        }
        let Some(scopes) = rust_scopes_of(&t.file_path, cx) else {
            continue;
        };
        let at = rust_node_offset(t, &scopes.line_starts, cx);
        let text = scopes.code.get(at..).unwrap_or_default();
        let Some(header) = rust_captures(
            &format!(
                r"\btrait\s+{}\b\s*(?:<(?:[^<>]|<(?:[^<>]|<[^<>]*>)*>)*>)?\s*:([^{{;]*?)(?:\bwhere\b[^{{]*)?\{{",
                regex::escape(&t.name)
            ),
            text,
        ) else {
            continue;
        };
        for b in split_rust_top_level(&header[1], b'+') {
            if b.starts_with('\'') {
                continue;
            }
            if let Some((path, name, _)) = rust_path_head(b) {
                let supers: Vec<Node> = rust_type_lookup(&name, &path, &t.file_path, at, r, cx)
                    .0
                    .into_iter()
                    .filter(|n| n.kind == NodeKind::Trait)
                    .collect();
                found.extend(rust_trait_methods(&supers, method, r, cx, depth + 1));
            }
        }
    }
    found
}
