//! What a rebuild lease protects (4fdda779 fences.ts:39-43).

use serde::{Deserialize, Serialize};

/// An index rebuild's lease or an index removal's lease.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FenceKind {
    Index,
    Release,
}
