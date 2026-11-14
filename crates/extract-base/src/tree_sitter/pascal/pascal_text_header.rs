//! A routine header in Pascal source text (the fork's PASCAL_TEXT_HEADER, tree-sitter.ts:806-807).

use super::PASCAL_JS_SPACE;
use regex::Regex;
use std::sync::LazyLock;

/// `/^(\s*)(?:class\s+)?(?:procedure|function|constructor|destructor|operator)\s+([A-Za-z_]\w*(?:<[^>]*>)?(?:\.[A-Za-z_]\w*(?:<[^>]*>)?)*)/i`:
/// group 1 the header's indentation, group 2 its dotted name. JavaScript's `\s` and ASCII `\w`; the `i` flag folds
/// ASCII letters only (without `u`, `ſ` is no `s` and the Kelvin sign no `k`).
pub(crate) static PASCAL_TEXT_HEADER: LazyLock<Regex> = LazyLock::new(|| {
    let s = PASCAL_JS_SPACE;
    let word = r"[A-Za-z_][A-Za-z0-9_]*(?:<[^>]*>)?";
    let keyword = "(?i-u:procedure|function|constructor|destructor|operator)";
    Regex::new(&format!(r"^({s}*)(?:(?i-u:class){s}+)?{keyword}{s}+({word}(?:\.{word})*)"))
    .unwrap_or_else(|err| panic!("invalid Pascal text header regex: {err}"))
});
