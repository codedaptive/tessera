//! `staging_pid`: the seeder's process id in a staging file's name.

use store::location::DATABASE_FILENAME;

/// The staged copy itself (no suffix) and SQLite's side files of it.
const STAGING_SUFFIXES: [&str; 4] = ["", "-journal", "-wal", "-shm"];

/// The pid in a name `staging_name` makes, in one of its SQLite side files (`-journal`, `-wal`, `-shm`), or in one
/// of its staged sidecar copies (`-search` and the rest of a sidecar file's name, ending `.db`:
/// `stage_search_sidecar`); None for any other name, a tag that is not lowercase hex, or a pid that is not a `u32`
/// (the fork's `SEED_STAGING_NAME`, seed.ts:353).
pub fn staging_pid(name: &str) -> Option<u32> {
    let rest = name.strip_prefix(DATABASE_FILENAME)?.strip_prefix(".seed-")?;
    let (pid, rest) = rest.split_once('-')?;
    let (tag, suffix) = rest.split_once(".tmp")?;
    let hex_tag = !tag.is_empty() && tag.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    let digits = !pid.is_empty() && pid.bytes().all(|b| b.is_ascii_digit());
    let sidecar = suffix.strip_prefix("-search").is_some_and(|rest| rest.ends_with(".db"));
    if !hex_tag || !digits || !(STAGING_SUFFIXES.contains(&suffix) || sidecar) {
        return None;
    }
    pid.parse().ok()
}
