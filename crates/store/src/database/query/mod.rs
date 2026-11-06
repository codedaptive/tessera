//! store's modules from the store lane.

pub(super) mod ascending;
pub(super) mod kinds_in;
pub(super) mod projected;
pub(super) mod query_mapped;
pub(super) mod reference_kinds_in;
pub(super) mod text_column;
pub(super) mod text_eq;
#[cfg(test)]
mod text_column_tests;
pub(super) mod text_in_chunks;
#[cfg(test)]
mod kinds_in_tests;
#[cfg(test)]
mod query_mapped_tests;
#[cfg(test)]
mod reference_kinds_in_tests;
#[cfg(test)]
mod text_in_chunks_tests;
