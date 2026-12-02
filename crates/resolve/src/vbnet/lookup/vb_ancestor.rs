//! `VbAncestor`: a type a VB.NET type inherits, with its type arguments there.

use std::collections::HashMap;

use ::shared::Node;

use crate::vbnet::types::VbType;

/// A type a VB.NET type inherits, with what its type parameters (lowercased) stand for there: `T` -> `SiteSettings`
/// (fork `VbAncestor`, vbnet-receivers.ts:554-558).
#[derive(Clone, Debug)]
pub(crate) struct VbAncestor {
    pub(crate) node: Node,
    pub(crate) args: HashMap<String, VbType>,
}
