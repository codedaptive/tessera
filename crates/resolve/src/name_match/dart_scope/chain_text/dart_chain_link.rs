//! `DartChainLink`: one link of a Dart chain.

/// A link of a Dart chain (fork `DartChainLink`, `name-matcher.ts:5427`): `.name`, `.name<…>(…)` (`call`, with the
/// type arguments written), or a subscript `[…]` (`index`, with no name).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DartChainLink {
    pub(crate) name: String,
    pub(crate) type_args: Vec<String>,
    pub(crate) call: bool,
    pub(crate) index: bool,
}
