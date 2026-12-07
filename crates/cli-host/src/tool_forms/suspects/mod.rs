//! `<program> suspects`: the argument parser, the argument check and the result writer behind `suspects_command`,
//! which asks the machine server for the answer.

mod suspects_command;
pub use suspects_command::suspects_command;
mod suspects_cli_args;
mod parse_suspects_cli_args;
mod suspects_handler_args;
mod write_suspects_result;
#[cfg(test)]
mod parse_suspects_cli_args_tests;
#[cfg(test)]
mod suspects_handler_args_tests;
#[cfg(test)]
mod write_suspects_result_tests;
#[cfg(test)]
mod suspects_command_tests;
