//! `MODULE_PARKED_SQL`: the rows parked under a module.

/// The partial `WHERE` of the indexes that find the rows parked under a module: failed, with a `module:` tail.
pub const MODULE_PARKED_SQL: &str = "status = 'failed' AND name_tail GLOB 'module:*'";
