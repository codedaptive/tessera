//! `MacroCall`: one entry of what the fork's `cppMacroInvocations` returns.

/// An invocation of a macro in code, with its arguments as written.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MacroCall {
    /// The macro's name.
    pub(crate) name: String,
    /// The offset of the name.
    pub(crate) at: usize,
    /// The offset just past the `)` that closes the arguments.
    pub(crate) end: usize,
    /// Each argument's units, comments turned to a space, not trimmed.
    pub(crate) args: Vec<Vec<u16>>,
}
