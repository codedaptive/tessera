//! `BuilderPush`: a message the builder sends unasked (the fork's `BuilderPush`).

use serde::{Deserialize, Serialize};

use super::{BuildProgress, BuilderFreshness};

/// `ready` once, when the builder can take requests; `freshness` whenever a held root's watcher state or pending set
/// changed; `released` when the builder let a root go on its own account; `progress` while the cold build of an
/// `init` or `index` runs, one kept report (`ProgressThinning`) of that build for each such request waiting on it,
/// before that request's reply. `freshness` and `released` carry the index folder of the hold they are about (SPEC
/// rule 39), left out of the line when `None`, the default folder; an absent or null `folder` reads as `None`.
/// `progress` names its request as `request`, never `id`: a message with an `id` reads as a reply (`BuilderToServer`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum BuilderPush {
    Ready {
        pid: u32,
    },
    Freshness {
        state: BuilderFreshness,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    Released {
        root: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    Progress {
        request: u64,
        progress: BuildProgress,
    },
}
