//! `Specifier`: one `{ ... }` import or export specifier.

/// A specifier as the name it takes from the module and the name it binds.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Specifier {
    pub imported: String,
    pub local: String,
}
