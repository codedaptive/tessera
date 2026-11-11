//! Store: Tessera's index database, on PersistenceKit (rulings R-2, R-3). It holds the format (`schema`), the
//! database itself (`Store`: open, write, look up, delete, count), where the index file is, the mapping between
//! `::shared` types and column values, and the tails failed references are parked under.
//! The database API includes `Store` and re-exported types such as `TruncateOutcome`, as well as the free WAL
//! functions `checkpoint_wal_only` and `resolve_wal_heal_bytes`.

mod database;
pub mod location;
pub mod reference_tail;
pub mod row;
pub mod schema;
pub mod wsl;
pub use database::checkpoint_wal_only;
pub use database::resolve_wal_heal_bytes;
pub use database::BatchReport;
pub use database::CatalogNode;
pub use database::DominantFileResult;
pub use database::GraphCounts;
pub use database::ImportInto;
pub use database::NameSubstringMatch;
pub use database::NameSubstringOptions;
pub use database::ReplaceReport;
pub use database::ResolutionEdge;
pub use database::Store;
pub use database::StoreBatch;
pub use database::StoreError;
pub use database::SynthesisReplaceReport;
pub use database::TruncateOutcome;
pub use database::WAL_HEAL_THRESHOLD_BYTES;
#[cfg(test)]
mod test_dir;
