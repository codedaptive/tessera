//! `SYNTHESIS_PENDING_KEY`: the metadata key that marks a synthesis still owed (fork 4fdda779, src/index.ts:1226).

/// Metadata key whose value `"1"` means the stored synthesized edges are out of date and a later sync reruns
/// synthesis; `"0"` once a run has written them.
pub const SYNTHESIS_PENDING_KEY: &str = "synthesis_pending";
