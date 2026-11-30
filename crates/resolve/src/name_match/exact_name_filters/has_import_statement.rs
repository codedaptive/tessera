//! `has_import_statement`: whether JS/TS code holds an `import` statement.

use super::has_match::has_match;

/// Fork `HAS_IMPORT_STATEMENT` (`name-matcher.ts:1936`): a line-initial `import` followed by a name, brace, star or
/// quote, so a dynamic `import(` does not count. `code` is comment-stripped and string-blanked.
pub(super) fn has_import_statement(code: &str) -> bool {
    has_match(r#"(?m)^[ \t]*import[\s{*'"]"#, code)
}
