//! Store: Tessera's index database, on PersistenceKit (rulings R-2, R-3). It holds the format (`schema`), the
//! database itself (`Store`: open, write, look up, delete, count), where the index file is, the mapping between
//! `crate::shared` types and column values, and the tails failed references are parked under. Owned by the store
//! lane.

mod database;
pub mod location;
pub mod reference_tail;
pub mod row;
pub mod schema;
pub mod wsl;

pub use database::{
    resolve_wal_heal_bytes, BatchReport, CatalogNode, DominantFileResult, GraphCounts, ImportInto,
    NameSubstringMatch, NameSubstringOptions, ReplaceReport, ResolutionEdge, Store, StoreBatch,
    StoreError, WAL_HEAL_THRESHOLD_BYTES,
};

#[cfg(test)]
mod test_dir;
