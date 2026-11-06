//! `find_wildcard_reexports`: `export * from '...'` statements.

use std::sync::OnceLock;

use regex::Regex;

use super::boundary_before::boundary_before;
use super::is_id_continue::is_id_continue;
use crate::resolve::types::ReExport;

fn wildcard_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(concat!(
            r#"^export\s*(?:type\s*)?\*(?:\s*as(?:\s+([$_\p{ID_Start}][$‌‍\p{ID_Continue}]*)"#,
            r#"|\s*("(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*')))?\s*from\s*['"]([^'"]+)['"]"#
        ))
        .expect("static pattern")
    })
}

/// `export [type] * from '...'` is a wildcard; `export * as ns from '...'` (or `as "my ns"`) exports the namespace
/// alone. `export` must be a whole word. Expects comment-free text.
pub(super) fn find_wildcard_reexports(cleaned: &str) -> Vec<ReExport> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(offset) = cleaned[from..].find("export") {
        let at = from + offset;
        from = at + "export".len();
        let after_word = cleaned[from..].chars().next().is_some_and(is_id_continue);
        if after_word || !boundary_before(cleaned, at) {
            continue;
        }
        let Some(caps) = wildcard_re().captures(&cleaned[at..]) else {
            continue;
        };
        let namespace = caps
            .get(1)
            .map(|m| m.as_str())
            .or_else(|| caps.get(2).map(|m| &m.as_str()[1..m.as_str().len() - 1]));
        let source = caps[3].to_string();
        out.push(match namespace.filter(|n| !n.is_empty()) {
            Some(ns) => ReExport::Namespace {
                exported_name: ns.to_string(),
                source,
            },
            None => ReExport::Wildcard { source },
        });
        from = at + caps[0].len();
    }
    out
}
