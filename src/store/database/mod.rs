//! The index database on PersistenceKit: `Store`, opened by the one writer (the builder) or by readers (the
//! server); batched writes in one transaction; the lookups other lanes need, as Kit predicates on plain indexes
//! (design note `store-core-design.md`, section 5); deleting a file's rows for a sync; counts; the node catalog and
//! revision a search sidecar reads; the WAL heal a writer open runs (`wal`). One folder per part; every `Store`
//! method is one file in its part's folder.

mod base;
mod counts;
mod explore;
mod query;
mod reads;
mod search;
mod wal;
mod writes;

pub(in crate::store) use base::kit_storage::kit_storage;
pub(in crate::store) use base::reader_busy_timeout_secs::READER_BUSY_TIMEOUT_SECS;
pub use base::{Store, StoreError};
pub use counts::GraphCounts;
pub use explore::{DominantFileResult, NameSubstringMatch, NameSubstringOptions};
pub use reads::{ImportInto, ResolutionEdge};
pub use search::CatalogNode;
pub use wal::{resolve_wal_heal_bytes, WAL_HEAL_THRESHOLD_BYTES};
pub use writes::{BatchReport, ReplaceReport, StoreBatch};

#[cfg(test)]
mod test_references;
#[cfg(test)]
mod test_store;
