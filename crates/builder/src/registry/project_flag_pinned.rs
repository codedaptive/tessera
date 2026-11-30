//! The pinned bit of a record's `flags` (fork 4fdda779 project-registry.ts:50-63). Never reuse or renumber a bit:
//! records on disk carry these values, and the fork's CodeGraph reads the same files.

/// Bit 0: the root is never idle-released from the server's project cache (`<PROGRAM_NAME> project pin`; see
/// `shared::PROGRAM_NAME`).
pub const PROJECT_FLAG_PINNED: u32 = 1 << 0;
