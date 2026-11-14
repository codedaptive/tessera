//! Command-line index maintenance, the `status` command and their supporting operations.

mod index_support;
mod index_commands;
mod status_command;
pub use index_commands::index_maintenance_command;
pub use status_command::status_command;
