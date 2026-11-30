//! What kind of index a registered root has. Its spellings are the store's `LAYER_KIND_INDEX` and
//! `LAYER_KIND_OVERLAY` (project_kind_to_string.rs, project_kind_try_from.rs).

use serde::{Deserialize, Serialize};

/// The kind of a registered root's index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub enum ProjectKind {
    /// An index of its own.
    Index,
    /// A layer over its base's index.
    Overlay,
}
