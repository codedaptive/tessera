//! `disk_hash`: the hash of a file's bytes as they are on disk.

use ::sha2::{Digest, Sha256};
use std::path::Path;

/// The lowercase hex SHA-256 of the bytes of the file at `path`: the spec's `hash`. It hashes the raw disk bytes,
/// unlike the stored `content_hash`, which hashes the indexed text (lossy UTF-8, or the oversize stamp). An
/// unreadable file is the read's error.
pub fn disk_hash(path: &Path) -> std::io::Result<String> {
    Ok(Sha256::digest(std::fs::read(path)?)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}
