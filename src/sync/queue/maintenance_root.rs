//! `MAINTENANCE_ROOT`: the queue root for maintenance not tied to an index.

/// A non-empty root for maintenance steps that apply to the builder as a whole. WAL TRUNCATE jobs instead use
/// their index's root, so each checkpoint names the index it concerns.
pub const MAINTENANCE_ROOT: &str = "(maintenance)";
