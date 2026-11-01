//! `VALUE_KEYWORDS`: the fork's `VALUE_KEYWORDS` (`src/extraction/vue-template-calls.ts`).

/// The keywords that end an operand, as an identifier does, so a `/` after one is division.
pub(crate) const VALUE_KEYWORDS: [&str; 6] = ["this", "super", "true", "false", "null", "undefined"];
