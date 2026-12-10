//! `DATABASE_FILENAME`: the index file's name.

/// The name of Ting's index file, `ccting.db`, inside a project's data directory. It is not the fork's
/// `codegraph.db`: the formats differ, and both tools can index the same project side by side, so neither opens
/// the other's file.
pub const DATABASE_FILENAME: &str = "ccting.db";
