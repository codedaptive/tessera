//! The `Store` type and its connection: opening as writer or reader, closing, errors, and the one write transaction every write runs in.

pub(super) mod close;
pub(super) mod connection;
pub(super) mod in_transaction;
pub(super) mod is_busy;
pub(super) mod is_not_a_database;
pub(super) mod kit_error;
pub(super) mod kit_storage;
pub(super) mod lock_connection;
pub(super) mod open_reader;
pub(super) mod open_writer;
pub(super) mod open_writer_with_busy_timeout;
pub(super) mod path;
pub(super) mod reader_busy_timeout_secs;
pub(super) mod reconnect;
pub(super) mod require_writer;
pub(super) mod rows;
pub(super) mod schema_version;
pub(super) mod store;
pub(super) mod store_error;
pub(super) mod write_transaction;

pub use store::Store;
pub use store_error::StoreError;

#[cfg(test)]
mod close_tests;
#[cfg(test)]
mod in_transaction_tests;
#[cfg(test)]
mod is_busy_tests;
#[cfg(test)]
mod is_not_a_database_tests;
#[cfg(test)]
mod kit_error_tests;
#[cfg(test)]
mod kit_storage_tests;
#[cfg(test)]
mod open_reader_tests;
#[cfg(test)]
mod open_writer_tests;
#[cfg(test)]
mod open_writer_with_busy_timeout_tests;
#[cfg(test)]
mod reader_busy_timeout_secs_tests;
#[cfg(test)]
mod schema_version_tests;
#[cfg(test)]
mod store_error_tests;
#[cfg(test)]
mod write_transaction_tests;
