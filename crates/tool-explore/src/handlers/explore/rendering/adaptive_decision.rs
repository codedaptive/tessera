//! A gated adaptive render cannot silently fall through to another mode when its section lacks room.
use super::BuiltSource;
pub(crate) enum AdaptiveDecision {
    NotApplicable,
    NoRoom,
    Source(BuiltSource),
}
