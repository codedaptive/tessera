//! Checkpoint command: its CLI side, its answer in the machine server, and their unit tests.

mod checkpoint_args;
mod checkpoint_cli_command;
mod checkpoint_command;
mod checkpoint_help;
mod failed;
mod format_checkpoint_json;
mod fresh_checkpoint;
mod parse_checkpoint_args;
mod print_checkpoint;
pub use checkpoint_cli_command::CheckpointCliCommand;
pub use checkpoint_command::checkpoint_command;
pub use format_checkpoint_json::format_checkpoint_json;

#[cfg(test)] mod parse_checkpoint_args_tests;
#[cfg(test)] mod checkpoint_help_tests;
#[cfg(test)] mod format_checkpoint_json_tests;
#[cfg(test)] mod fresh_checkpoint_tests;
#[cfg(test)] mod checkpoint_command_tests;
#[cfg(test)] mod checkpoint_cli_command_tests;
#[cfg(test)] mod print_checkpoint_tests;
#[cfg(test)] mod failed_tests;
