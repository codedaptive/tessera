//! `VbExtension`: a VB.NET extension method and the type it extends.

use ::shared::Node;

use crate::vbnet::types::VbType;

/// An extension method's declaration (fork `VbExtension`, vbnet-receivers.ts:1202-1206).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct VbExtension {
    pub(crate) node: Node,
    /// The type it extends; `None` when that is one of its own type parameters (it extends anything).
    pub(crate) param: Option<VbType>,
}
