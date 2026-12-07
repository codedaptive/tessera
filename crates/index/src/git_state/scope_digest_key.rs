//! `SCOPE_DIGEST_KEY`: the metadata key of the scope digest an index records with its revision.

/// The store metadata key holding the digest of the scope files the index was last brought up to date under (server
/// spec rule 11, Scope files): `codegraph.json`, the root `.gitignore`, the repository's `info/exclude` and git's
/// `core.excludesFile`. A catch-up that reads a different digest, or none, walks the whole tree again.
pub const SCOPE_DIGEST_KEY: &str = "indexed_scope_digest";
