//! Store: CodeGraph's SQLite index. It holds the schema text and its version, the ordered migrations, the tails
//! failed references are parked under, and the mapping between `crate::shared` types and column values; where the
//! index file is and how it is discarded; what a failed open reports, the Windows/WSL shared-index guidance among
//! it. Every SQL string the crate runs is in here. Owned by the store lane.

pub mod location;
pub mod open_error;
pub mod reference_tail;
pub mod row;
pub mod schema;
pub mod wsl;

#[cfg(test)]
mod test_dir;
