//! `MemberCheck`: what `member_check` found for one candidate.

/// What the implementation rules found for one candidate.
pub(super) enum MemberCheck {
    /// An implementation (or a requirement of a used container): excluded.
    Implementation,
    /// Not proven an implementation; with the external types its containing types conform to, when there are any.
    Unproven(Option<Vec<String>>),
}
