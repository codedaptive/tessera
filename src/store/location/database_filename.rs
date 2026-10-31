//! `DATABASE_FILENAME`: the index file's name.

/// The name of Tessera's index file inside a project's data directory. It is not the fork's `codegraph.db`: the
/// formats differ (R-2), and both tools can index the same project side by side, so neither may open the other's
/// file.
pub const DATABASE_FILENAME: &str = "tessera.db";
