//! `extract_re_exports`: a file's `export ... from` declarations.

use super::find_named_reexports::find_named_reexports;
use super::find_wildcard_reexports::find_wildcard_reexports;
use super::strip_js_comments::strip_js_comments;
use crate::types::ReExport;
use ::shared::Language;

/// The re-exports of JS/TS text, used to chase a symbol through barrel files: wildcards (`export * from`,
/// `export * as ns from`) first, then named ones (`export { a, b as c } from`, `export { default as Foo } from`, and
/// TypeScript's `type` forms of each). Comments are stripped first so a commented-out `// export { x } from '...'`
/// makes no phantom edge. Empty for every other language until its resolver is ported (Python re-exports through its
/// imports).
pub fn extract_re_exports(content: &str, language: Language) -> Vec<ReExport> {
    use ::shared::language::Language::*;
    if !matches!(language, Typescript | Javascript | Tsx | Jsx | Arkts) {
        return Vec::new();
    }
    let cleaned = strip_js_comments(content);
    let mut out = find_wildcard_reexports(&cleaned);
    out.extend(find_named_reexports(&cleaned));
    out
}
