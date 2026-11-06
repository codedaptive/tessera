//! `VOID_ELEMENTS`: the fork's `VOID_ELEMENTS` (`src/extraction/vue-template-calls.ts`).

/// The HTML elements that never have children: no closing tag, no scope of their own.
pub(crate) const VOID_ELEMENTS: [&str; 14] =
    ["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr"];
