//! `VbReceiver`: what a VB.NET receiver path reaches.

use ::shared::Node;

use crate::vbnet::types::VbType;

/// What a receiver path reaches: the project type whose members are read through it, and how (fork `VbReceiver`,
/// vbnet-receivers.ts:1464-1479).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct VbReceiver {
    /// The parts of the project type the receiver names or holds a value of; none for an outside type.
    pub(crate) owners: Vec<Node>,
    /// The type a value is declared as, with the type arguments it gives; none through a type's name.
    pub(crate) typed: Option<VbType>,
    /// The receiver names a type (`AppSession`, `Outer.Mode`), whose own members are read, not a value.
    pub(crate) through_type: bool,
    /// The name is a value whose type has the same name (`theme As Theme`): VB.NET's "Color Color" rule.
    pub(crate) color_color: bool,
    /// The receiver names a namespace (`Billing`, `Acme.Billing`), whose types and Modules' members are read through
    /// it: its full segments. No owners.
    pub(crate) namespace: Option<Vec<String>>,
}
