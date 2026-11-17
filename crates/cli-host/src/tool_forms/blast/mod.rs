//! `tessera blast`: the argument refusal and parser and the result writer behind `blast_command`.

mod blast_command;
pub use blast_command::blast_command;
mod blast_cli_args;
mod parse_blast_argv;
mod refuse_blast_args;
mod blast_handler_args;
mod write_blast_result;
#[cfg(test)]
mod parse_blast_argv_tests;
#[cfg(test)]
mod blast_handler_args_tests;
#[cfg(test)]
mod write_blast_result_tests;
#[cfg(test)]
mod blast_command_tests;
#[cfg(test)]
mod refuse_blast_args_tests;
