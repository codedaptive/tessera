//! The layer record of a root registered over a base (spec rule 11).

use super::ProjectKind;
use serde::{Deserialize, Serialize};

/// A root registered over a base: its canonical root, its kind, and its base (the base's canonical root as the
/// caller passed it, stored as given). Kept in a file of its own under `project-layers/` (`layer_path`), not in the
/// record, so the record and the projects list keep the fork's shape.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectLayer {
    pub root: String,
    pub kind: ProjectKind,
    pub base: String,
}
