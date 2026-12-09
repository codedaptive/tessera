//! `ClaimedBase`: what `base_claim` reads from a layer's base that has settled on a revision.
//!
//! No sibling test: a plain struct, proven through `zit_catch_up_treats_an_empty_claim_or_fold_mark_as_a_moved_base`
//! (crates/tessera/tests/sync/overlay_wire.rs).

/// A base's settled revision, as `base_claim` read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimedBase {
    /// The base's content revision: the pin a layer built now is taken at.
    pub pin: u64,
    /// The base's recorded commit (`INDEXED_AT_COMMIT_KEY`), never empty.
    pub commit: String,
    /// Whether the base's incomplete mark (`INDEX_INCOMPLETE_KEY`) is set: a job is under way on it or was cut short
    /// (server spec rule 56). A caller that takes a new pin refuses such a base; one that keeps an existing pin does
    /// not.
    pub job_under_way: bool,
}
