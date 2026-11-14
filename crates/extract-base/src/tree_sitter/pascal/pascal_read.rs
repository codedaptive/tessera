//! A bare Pascal name read in an expression, held until the file shows whether it is a variable (tree-sitter.ts:919).

use ::shared::UnresolvedReference;

/// The reference the read makes, the class of the routine it is read in (`""`: none) and the lowercased name.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PascalRead {
    pub(crate) reference: UnresolvedReference,
    pub(crate) scope: String,
    pub(crate) name: String,
}
