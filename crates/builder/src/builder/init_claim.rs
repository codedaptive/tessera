//! `init_claim`: what `claim_init_root` found when an `init` tried to reserve a root.

/// What `claim_init_root` found.
pub(super) enum InitClaim {
    /// The key is now in `building`, this `init`'s: every exit before its build is queued takes it out again.
    Claimed,
    /// Work on the root is under way here (its key already in `building`): a seed or cold build, an index being
    /// closed (and reheld if the close fails) or removed, an abandoned index being discarded, or another `init`'s
    /// claim. Nothing was changed.
    UnderWay,
    /// Another process's rebuild holds the root (`rebuild.pid`); nothing was changed.
    RebuildHeld,
}
