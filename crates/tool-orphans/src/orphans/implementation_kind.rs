//! `Implementation`: which implementation rule `implementation_of` found for one symbol.
//!
//! A plain enum, so it has no test; `implementation_of_tests.rs` (`zut_implementation_*`) checks each variant through
//! `implementation_of`.

use super::OrphanNode;

/// Which implementation rule holds for one symbol, in `implementation_of`'s order, or that none does.
#[derive(Debug, PartialEq)]
pub(super) enum Implementation {
    /// A requirement: the symbol is a member of this interface, trait or protocol, which has a counted use.
    Requirement(OrphanNode),
    /// An indexed conformance: a type its conforming types reach holds a member of its name (`implements_indexed`).
    Indexed,
    /// An external conformance: `external_requirements` lists its name for a type the index did not resolve.
    External,
    /// Not proven an implementation; with the external types its containing types conform to, when there are any.
    Unproven(Option<Vec<String>>),
}
