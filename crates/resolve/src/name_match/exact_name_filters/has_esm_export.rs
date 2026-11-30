//! `has_esm_export`: whether JS/TS code exports in ESM form or declares into the global scope.

use super::has_match::has_match;

/// Fork `HAS_ESM_EXPORT` (`name-matcher.ts:1950`): any line-initial `export` form, or a `declare global` block, which
/// gives names to every file. `code` is comment-stripped and string-blanked.
pub(super) fn has_esm_export(code: &str) -> bool {
    has_match(r"(?m)^[ \t]*export[\s{*]|^[ \t]*declare\s+global\b", code)
}
