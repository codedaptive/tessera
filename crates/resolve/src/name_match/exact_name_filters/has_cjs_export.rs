//! `has_cjs_export`: whether JS/TS source exports in CommonJS form.

use super::has_match::has_match;

/// Fork `HAS_CJS_EXPORT` (`name-matcher.ts:1951`): a CommonJS export in its dot or bracket form. Read on the raw
/// source because a template interpolation, which blanking empties, can hold one.
pub(super) fn has_cjs_export(source: &str) -> bool {
    has_match(r"\bmodule\.exports\b|\bexports\s*[.\[]", source)
}
