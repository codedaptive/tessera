//! store's modules from the store lane.

mod base;
mod counts;
mod explore;
mod query;
mod reads;
mod search;
mod wal;
mod writes;
pub use base::Store;
pub use base::StoreError;
pub use counts::GraphCounts;
pub use explore::DominantFileResult;
pub use explore::NameSubstringMatch;
pub use explore::NameSubstringOptions;
pub use reads::ImportInto;
pub use reads::ResolutionEdge;
pub use search::CatalogNode;
pub use wal::resolve_wal_heal_bytes;
pub use wal::WAL_HEAL_THRESHOLD_BYTES;
pub use writes::BatchReport;
pub use writes::ReplaceReport;
pub use writes::StoreBatch;
#[cfg(test)]
mod test_references;
#[cfg(test)]
mod test_store;
