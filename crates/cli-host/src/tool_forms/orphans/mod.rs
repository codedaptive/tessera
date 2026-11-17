//! `tessera orphans`: the argument parser, the handler's arguments and the result writer behind
//! `orphans_command`.

mod orphans_command;
pub use orphans_command::orphans_command;
mod orphans_cli_args;
mod parse_orphans_cli_args;
mod orphans_handler_args;
mod write_orphans_result;
#[cfg(test)]
mod parse_orphans_cli_args_tests;
#[cfg(test)]
mod orphans_handler_args_tests;
#[cfg(test)]
mod write_orphans_result_tests;
#[cfg(test)]
mod orphans_command_tests;
