//! One root's record file (fork 4fdda779 project-registry.ts:95-98).

use super::registry_dir;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// `<registry dir>/<first 16 hex digits of sha256(canonical_root)>.json`: named by a hash of the canonical root, so
/// every spelling of a directory lands on one record, and the same name the fork gives it.
pub fn record_path(state_dir: &Path, canonical_root: &str) -> PathBuf {
    let digest = Sha256::digest(canonical_root.as_bytes());
    let hash: String = digest[..8].iter().map(|b| format!("{b:02x}")).collect();
    registry_dir(state_dir).join(format!("{hash}.json"))
}
