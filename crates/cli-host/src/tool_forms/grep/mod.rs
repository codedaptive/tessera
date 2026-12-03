//! `<program> grep`: the argument parser and the answer writer behind `grep_command`, which the machine server
//! answers through `GrepCliCommand`.

mod grep_cli_command;
mod grep_command;
pub use grep_cli_command::GrepCliCommand;
pub use grep_command::grep_command;
mod grep_cli_args;
mod grep_usage;
#[cfg(test)]
mod grep_usage_tests;
mod parse_grep_args;
mod write_grep_answer;
#[cfg(test)]
mod parse_grep_args_tests;
#[cfg(test)]
mod write_grep_answer_tests;
#[cfg(test)]
mod grep_cli_command_tests;
#[cfg(test)]
mod grep_command_tests;
