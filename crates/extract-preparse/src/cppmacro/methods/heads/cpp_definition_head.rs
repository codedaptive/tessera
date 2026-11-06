//! `CppDefinitionHead`: the fork's interface of that name in `cpp-macro-methods.ts`.

/// A method definition at the top level of a macro's expansion.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CppDefinitionHead {
    /// The receiver as written, template arguments dropped (`Descriptor`, `internal::ExtensionSet`).
    pub(crate) receiver: String,
    /// The method's name (an explicit specialization's arguments dropped; an operator's kept whole).
    pub(crate) name: String,
    /// The text before the receiver, trimmed: specifiers and the return type (`inline const FileDescriptor*`).
    pub(crate) return_text: Vec<u16>,
    /// Everything up to the body's `{`, whitespace collapsed to one space and trimmed.
    pub(crate) head: String,
}
