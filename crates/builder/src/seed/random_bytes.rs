//! `random_bytes`: unpredictable bytes for a seed nonce or a staging tag.

use std::io::Read;

/// `N` bytes from the system's random source (the fork's `crypto.randomBytes`). Read from `/dev/urandom` because
/// no workspace crate depends on a random-number crate and the hash-of-clock ids `new_job_id` makes are unique, not
/// unpredictable; a seed nonce tells one index from another a process may plant, so it must not be guessable.
pub(super) fn random_bytes<const N: usize>() -> std::io::Result<[u8; N]> {
    let mut bytes = [0; N];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes)
}
