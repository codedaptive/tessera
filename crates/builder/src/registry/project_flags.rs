//! The bits of a record's `flags` (fork 4fdda779 project-registry.ts:50-63). Never reuse or renumber a bit: records
//! on disk carry these values, and the fork's CodeGraph reads the same files.

/// Bit 0: the root is never idle-released from the server's project cache (`codegraph project pin`).
pub const PROJECT_FLAG_PINNED: u32 = 1 << 0;

/// Bit 1: CodeGraph made an index at this root on its own (copied in from a sibling worktree, or cold-built by the
/// builder), so teardown may delete it once the worktree is gone, and only the one holding the record's seed nonce.
pub const PROJECT_FLAG_SEEDED: u32 = 1 << 1;
