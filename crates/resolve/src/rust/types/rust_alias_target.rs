//! `rust_alias_target`: type aliases and custom Deref target text retain their declaration's scope.

use super::{rust_captures, RustWrittenType};
use crate::rust::modules::rust_node_offset;
use crate::rust::scope::rust_scopes_of;
use crate::rust::RustCx;
use ::shared::Node;

pub(crate) fn rust_alias_target(alias: &Node, cx: RustCx) -> Option<RustWrittenType> {
    let scopes = rust_scopes_of(&alias.file_path, cx)?;
    let start = rust_node_offset(alias, &scopes.line_starts, cx);
    let text = scopes
        .code
        .get(start.saturating_sub(64)..(start + 2000).min(scopes.code.len()))?;
    let m = rust_captures(
        &format!(
            r"\btype\s+{}\b\s*(?:<([^=;]*?)>)?\s*=\s*([^;]+);",
            regex::escape(&alias.name)
        ),
        text,
    )?;
    Some(RustWrittenType {
        text: m[2].trim().to_string(),
        file: alias.file_path.clone(),
        at: start,
        generics: Some(m[1].clone()),
        ..Default::default()
    })
}
