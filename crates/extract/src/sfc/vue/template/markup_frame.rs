//! `MarkupFrame`: the fork's `Frame` (`src/extraction/vue-template-calls.ts`).

use std::collections::HashSet;

/// An open element of the template, with what it binds for its subtree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MarkupFrame {
    /// The element name as written.
    pub(crate) tag: String,
    /// The `v-for` aliases and slot props it binds; None when it binds none.
    pub(crate) locals: Option<HashSet<String>>,
    /// It carries `v-pre`: Vue does not compile its subtree.
    pub(crate) pre: bool,
}
