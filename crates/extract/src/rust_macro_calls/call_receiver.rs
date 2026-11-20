//! `CallReceiver`: what a method call's receiver is, as far as the kernel's naming of the call depends on it.

/// The receiver of the next `.m(..)` in a chain, mirroring the receiver kinds kernel/src/rustlang.rs extract_call
/// and receiver_chain tell apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CallReceiver {
    /// A plain name or `self`, with no link yet: `x`, `self`.
    Root(String),
    /// Fields and method calls on a name or `self`, as the kernel writes them (`x.a.b()`), with their link count.
    Chain { text: String, links: usize },
    /// A call of a `::` path: `Foo::new` for `Foo::new()`.
    PathCall(String),
    /// A literal: a method called on it is no call at all.
    Literal,
    /// A `macro_rules!` metavariable (`$o`), unknown until expansion: nothing on it is named.
    Metavariable,
    /// Anything else: a method called on it is named by its bare name.
    Other,
}
