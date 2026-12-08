//! `BuilderPush`: a message the builder sends unasked (the fork's `BuilderPush`).

use serde::{Deserialize, Serialize};

use super::BuilderFreshness;

/// `ready` once, when the builder can take requests; `freshness` whenever a held root's watcher state or pending set
/// changed; `released` when the builder let a root go on its own account. `freshness` and `released` carry the
/// index folder of the hold they are about (SPEC rule 39), left out of the line when `None`, the default folder; an
/// absent or null `folder` reads as `None`.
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
}
