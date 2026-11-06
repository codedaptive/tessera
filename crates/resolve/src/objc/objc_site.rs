//! `ObjcSite`: what an Objective-C reference's site lets a by-name candidate be.

use super::objc_shape::ObjcShape;
use crate::resolve::types::UnresolvedRef;

/// An Objective-C reference's site, read once for every candidate of its name (the Objective-C filters of the fork's
/// `matchByExactName`). Built by `ObjcSite::read`; asked with `ObjcSite::admits`.
pub struct ObjcSite<'r> {
    pub(super) r: &'r UnresolvedRef,
    pub(super) shape: Option<ObjcShape>,
    pub(super) hierarchy: Option<Vec<String>>,
}
