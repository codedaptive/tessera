//! The record a registration writes (fork 4fdda779 project-registry.ts:247-270), without the file or the lock.

use super::{RegisterOptions, RegisteredProject, PROJECT_FLAG_SEEDED};

/// `existing` updated by `opts`, with its root set to `canonical_root`; with no record, a new one with no flags and
/// no common dir, registered at `now_iso`. Never clears a bit: `seeded: false` on a seeded root leaves it seeded. A
/// Some `common_dir` replaces the recorded one; a non-empty `seed_nonce` replaces the recorded nonce (each new seed
/// or cold build brings its own), so pinning a seeded root keeps its nonce.
pub fn merge_record(
    existing: Option<RegisteredProject>,
    canonical_root: &str,
    opts: &RegisterOptions,
    now_iso: &str,
) -> RegisteredProject {
    let mut rec = existing.unwrap_or_else(|| RegisteredProject {
        root: String::new(),
        common_dir: None,
        flags: 0,
        registered_at: now_iso.to_owned(),
        seed_nonce: None,
    });
    rec.root = canonical_root.to_owned();
    if let Some(dir) = &opts.common_dir {
        rec.common_dir = Some(dir.clone());
    }
    if opts.seeded {
        rec.flags |= PROJECT_FLAG_SEEDED;
    }
    if let Some(nonce) = opts.seed_nonce.as_ref().filter(|n| !n.is_empty()) {
        rec.seed_nonce = Some(nonce.clone());
    }
    rec
}
