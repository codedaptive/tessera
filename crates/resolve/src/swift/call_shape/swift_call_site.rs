//! `SwiftCallSite`: what a bare Swift call's site lets a by-name candidate be.

use super::swift_call::SwiftCall;
use ::resolve_base::types::UnresolvedRef;

/// A bare Swift call's site, read once for every candidate of its name (the Swift filter and ranking of the fork's
/// `matchByExactName`). Built by `SwiftCallSite::read`; asked with `admits`, then `nearest`.
pub struct SwiftCallSite<'r> {
    pub(super) r: &'r UnresolvedRef,
    pub(super) call: Option<SwiftCall>,
    pub(super) hierarchy: Vec<(String, usize)>,
}
