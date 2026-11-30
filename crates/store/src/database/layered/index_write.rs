//! `IndexWrite`: the write API a writer uses across layers, one bound for writers.

use super::edge_writes::EdgeWrites;
use super::file_writes::FileWrites;
use super::metadata_writes::MetadataWrites;
use super::reference_writes::ReferenceWrites;
use super::synthesis_writes::SynthesisWrites;

/// Every write a writer of the index makes through a trait, as one bound (`&dyn IndexWrite` or `impl IndexWrite`).
/// Anything that implements all its parts implements it; `Store` does, as a single layer, and `LayeredStore` does,
/// writing its overlay over a base and answering as a single layer would after the same writes. The rowid-keyed writes
/// (`delete_edges_by_id`, `delete_references_by_row_id`, `park_references`, `replace_edges_with_references`,
/// `persist_resolve_batch`) stay inherent on `Store`, outside it: a rowid is never used to name a row across layers,
/// and the overlay write handle (`LayeredStore::into_store`) refuses them (`StoreError::RowIdOnOverlay`).
pub trait IndexWrite: FileWrites + EdgeWrites + ReferenceWrites + MetadataWrites + SynthesisWrites {}

impl<T: FileWrites + EdgeWrites + ReferenceWrites + MetadataWrites + SynthesisWrites + ?Sized> IndexWrite for T {}
