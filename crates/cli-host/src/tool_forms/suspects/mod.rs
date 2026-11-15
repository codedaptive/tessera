//! `tessera suspects`: the argument parser, the argument check, the project lookup and the result writer behind
//! `suspects_command`.

mod suspects_command;
pub use suspects_command::suspects_command;
mod suspects_cli_args;
mod parse_suspects_cli_args;
mod suspects_handler_args;
mod open_suspects_project;
mod write_suspects_result;
#[cfg(test)]
mod parse_suspects_cli_args_tests;
#[cfg(test)]
mod suspects_handler_args_tests;
#[cfg(test)]
mod open_suspects_project_tests;
#[cfg(test)]
mod write_suspects_result_tests;
#[cfg(test)]
mod suspects_command_tests;
