//! Command-line index maintenance, the `status`, `unlock` and `version` commands and their supporting operations.

mod index_support;
mod index_commands;
mod small_commands;
mod status_command;
#[cfg(test)] #[path = "../build/watched_ref.rs"] mod watched_ref;
#[cfg(test)] #[path = "../build/watched_ref_tests.rs"] mod watched_ref_tests;
pub use index_commands::index_maintenance_command;
pub use small_commands::{unlock_command, version_command};
pub use status_command::{status_command, StatusCliCommand};
