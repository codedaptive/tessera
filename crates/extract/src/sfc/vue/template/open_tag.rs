//! `OpenTag`: what the fork's `parseOpenTag` (`src/extraction/vue-template-calls.ts`) returns.

use super::TagAttr;

/// An opening tag of the template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OpenTag {
    /// The element name as written.
    pub(crate) name: String,
    /// Its attributes, in order.
    pub(crate) attrs: Vec<TagAttr>,
    /// The offset just past the tag (past its `>` or `/>`), or the scanned range's end.
    pub(crate) close: usize,
    /// It ends `/>`.
    pub(crate) self_closing: bool,
}
