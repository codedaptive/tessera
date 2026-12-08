//! `InitAnswer`: the builder's `init` reply.

use serde::{Deserialize, Serialize};

use super::BuildAnswer;

/// How an `init` ended, tagged by `outcome`: the root already had an index (`alreadyInitialized`, its canonical
/// `root`), or it was built now (`built`, the build's `BuildAnswer`, which may report a build that did not succeed,
/// with `schemalessRebuilt`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum InitAnswer {
    AlreadyInitialized { root: String },
    Built {
        build: BuildAnswer,
        /// True when init discarded a database file left without its schema (`has_schemaless_db`) before this build;
        /// the caller can print the fork's warning from it. An answer without it reads as false.
        #[serde(default)]
        schemaless_rebuilt: bool,
    },
}
