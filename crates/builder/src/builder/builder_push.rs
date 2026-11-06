//! `BuilderPush`: a message the builder sends unasked (the fork's `BuilderPush`).

use serde::{Deserialize, Serialize};

use super::BuilderFreshness;

/// `ready` once, when the builder can take requests; `freshness` whenever a held root's watcher state or pending set
/// changed; `released` when the builder let a root go on its own account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum BuilderPush {
    Ready { pid: u32 },
    Freshness { state: BuilderFreshness },
    Released { root: String },
}
