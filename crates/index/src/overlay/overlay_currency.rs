//! `OverlayCurrency`: whether an overlay can answer for its stack as it stands.

/// What `overlay_currency_of` finds of a layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayCurrency {
    /// Pinned to the base's current content revision, no build under way, and the base claims a revision with no
    /// fold or unfinished job under way: the stack can answer.
    Current,
    /// A build stopped partway (`OVERLAY_BUILD_KEY` reads "1"): the builder must finish it before the stack answers.
    Marked,
    /// The base moved past the pin, the overlay is unpinned, or the base claims no revision, is folding or has an unfinished job: the
    /// overlay must be rebuilt once the base records a revision.
    Stale,
}
