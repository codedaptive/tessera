//! `is_prerequisite`: the reference kinds resolved before every other.

use crate::resolve::types::UnresolvedRef;
use crate::shared::{EdgeKind, ReferenceKind};

/// `imports`, `extends` and `implements` resolve first: a dependent reference (a call) reads the edges they make
/// (fork `isPrerequisite`).
pub(super) fn is_prerequisite(r: &UnresolvedRef) -> bool {
    matches!(
        r.reference_kind,
        ReferenceKind::Edge(EdgeKind::Imports | EdgeKind::Extends | EdgeKind::Implements)
    )
}
