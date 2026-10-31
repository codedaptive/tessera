//! `CppMacro`: the fork's interface of that name in `cpp-macro-methods.ts`.

/// A function-like macro a file defines (not a variadic one: none defines a method in practice).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CppMacro {
    /// Its name.
    pub(crate) name: String,
    /// Its parameters, trimmed.
    pub(crate) params: Vec<String>,
    /// Its replacement text (UTF-16 units): continuations spliced, comments blanked.
    pub(crate) body: Vec<u16>,
    /// The offset of its `#`.
    pub(crate) at: usize,
}
