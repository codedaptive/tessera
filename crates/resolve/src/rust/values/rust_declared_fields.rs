//! `rust_declared_fields`: field type text comes only from its owner's declaration.

use super::RustFields;
use crate::rust::modules::rust_node_offset;
use crate::rust::scope::rust_scopes_of;
use crate::rust::scopes::angle_close;
use crate::rust::scopes::skip_space;
use crate::rust::scopes::split_rust_top_level;
use crate::rust::types::rust_captures;
use crate::rust::RustCx;
use ::shared::Node;

pub(crate) fn rust_declared_fields(decl: &Node, cx: RustCx) -> Option<RustFields> {
    let scopes = rust_scopes_of(&decl.file_path, cx)?;
    let start = rust_node_offset(decl, &scopes.line_starts, cx);
    let suffix = scopes.code.get(start..)?;
    let re = regex::Regex::new(&format!(r"\b{}\b", regex::escape(&decl.name))).ok()?;
    let m = re.find(suffix.get(..512.min(suffix.len())).unwrap_or(suffix))?;
    let mut p = skip_space(scopes.code.as_bytes(), start + m.end());
    let mut fields = RustFields::default();
    if scopes.code.as_bytes().get(p) == Some(&b'<') {
        let end = angle_close(scopes.code.as_bytes(), p, scopes.code.len())?;
        fields.generics = scopes.code.get(p + 1..end)?.to_string();
        p = end + 1;
    }
    let open = scopes
        .code
        .as_bytes()
        .iter()
        .enumerate()
        .skip(p)
        .find(|(_, c)| b"({;,}".contains(c))
        .map(|(i, _)| i)?;
    let Some(end) = scopes.close.get(&open) else {
        return Some(fields);
    };
    for part in split_rust_top_level(scopes.code.get(open + 1..*end)?, b',') {
        let no_attr = regex::Regex::new(r"#\s*\[[^\[\]]*(?:\[[^\[\]]*\][^\[\]]*)*\]")
            .ok()?
            .replace_all(part, " ");
        let text = regex::Regex::new(r"^\s*pub\s*(?:\([^)]*\))?")
            .ok()?
            .replace(&no_attr, "");
        if scopes.code.as_bytes()[open] == b'(' {
            fields.tuple.push(text.trim().to_string());
        } else if let Some(m) = rust_captures(r"^\s*([A-Za-z_]\w*)\s*:\s*([\s\S]+)$", text.trim()) {
            fields.named.insert(m[1].clone(), m[2].trim().to_string());
        }
    }
    Some(fields)
}
