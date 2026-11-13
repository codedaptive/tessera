//! One root's registry record (fork 4fdda779 project-registry.ts:65-88), written with the fork's field names so
//! both read the same files.

use serde::{Deserialize, Serialize};

/// A registered root. `common_dir` is written as `null` when absent; `seed_nonce` is left out when absent, as the
/// fork's optional `seedNonce`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisteredProject {
    /// The canonical root (`shared::git::canonical_path`).
    pub root: String,
    /// Realpath of the repository's git common dir, recorded at registration; None outside git or when not recorded.
    pub common_dir: Option<String>,
    /// Bitmap of `PROJECT_FLAG_*`.
    pub flags: u32,
    /// ISO 8601 time of first registration; re-registering keeps it.
    pub registered_at: String,
    /// The nonce the last seed or cold build at this root wrote into its database. None when CodeGraph never made
    /// an index here; teardown then never deletes the index, it only unregisters the root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed_nonce: Option<String>,
}
