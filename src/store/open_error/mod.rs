//! What a failed open or call on the index database reports (the fork's `src/db/open-error.ts`): SQLite's own
//! message with its code, the path and a hint, in place of an unexplained failure.

mod call_failure;
mod connection_error;
mod database_open_error;
mod database_open_error_new;
mod open_failure;
mod open_hint;
mod sqlite_code_name;
mod sqlite_message;

pub(in crate::store) use call_failure::call_failure;
pub use connection_error::ConnectionError;
pub use database_open_error::DatabaseOpenError;
pub(in crate::store) use open_failure::open_failure;
pub(in crate::store) use sqlite_message::sqlite_message;

#[cfg(test)]
mod call_failure_tests;
#[cfg(test)]
mod connection_error_tests;
#[cfg(test)]
mod database_open_error_new_tests;
#[cfg(test)]
mod database_open_error_tests;
#[cfg(test)]
mod open_failure_tests;
#[cfg(test)]
mod open_hint_tests;
#[cfg(test)]
mod sqlite_code_name_tests;
#[cfg(test)]
mod sqlite_message_tests;
