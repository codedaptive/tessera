//! The `OrphansStore` over the index's read traits (fork store.ts `storeOn`).

mod as_strs;
mod failed_refs_over;
mod incoming_uses_over;
mod orphans_store_over;
mod orphans_store_over_orphans_store;
mod orphans_store_over_type;

pub use orphans_store_over::orphans_store_over;
pub use orphans_store_over_type::OrphansStoreOver;

#[cfg(test)]
mod as_strs_tests;
#[cfg(test)]
mod failed_refs_over_tests;
#[cfg(test)]
mod fake_reads_tests;
#[cfg(test)]
mod incoming_uses_over_tests;
#[cfg(test)]
mod orphans_store_over_orphans_store_tests;
#[cfg(test)]
mod orphans_store_over_tests;
