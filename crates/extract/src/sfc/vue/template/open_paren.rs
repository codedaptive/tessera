//! `OpenParen`: the fork's `Paren` (`src/extraction/vue-template-calls.ts`).

/// A `(` not closed yet in a template expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OpenParen {
    /// Its offset.
    pub(crate) open: usize,
    /// The index, among the calls found so far, of the call this paren opens; None when it opens none.
    pub(crate) call: Option<usize>,
    /// It opens a `function`'s parameter list.
    pub(crate) params: bool,
}
