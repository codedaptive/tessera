//! `PrevToken`: the fork's `Prev` (`src/extraction/vue-template-calls.ts`).

/// The class of the token before, as the expression lexer needs it: what may follow, and what a `/` means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PrevToken {
    /// The expression's start, an operator or an opening bracket: a `/` starts a regex.
    Start,
    /// A value (identifier, literal, closing bracket): a `/` is division.
    Operand,
    /// A `.` or `?.`: the next word is a member tail, not a path root.
    Dot,
    /// `new`: the call that follows constructs, so it is not a call.
    New,
    /// `function` or `class`: the next word is the declared name.
    Decl,
}
