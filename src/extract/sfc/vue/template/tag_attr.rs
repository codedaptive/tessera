//! `TagAttr`: the fork's `Attr` (`src/extraction/vue-template-calls.ts`).

use std::ops::Range;

/// One attribute of an opening tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TagAttr {
    /// Its name as written: `:to`, `@click`, `v-for`, `#default`.
    pub(crate) name: String,
    /// Where its value lies in the component file (inside any quotes); None for an attribute without `=`.
    pub(crate) value: Option<Range<usize>>,
}
