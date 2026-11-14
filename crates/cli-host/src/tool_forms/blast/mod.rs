//! `tessera blast`: the argument refusal and parser, the project lookup and the result writer behind `blast_command`.

mod blast_command;
pub use blast_command::blast_command;
mod blast_cli_args;
mod parse_blast_argv;
mod refuse_blast_args;
mod blast_handler_args;
mod open_blast_project;
mod write_blast_result;
#[cfg(test)]
mod parse_blast_argv_tests;
#[cfg(test)]
mod blast_handler_args_tests;
#[cfg(test)]
mod open_blast_project_tests;
#[cfg(test)]
mod write_blast_result_tests;
mod has_files_under;
#[cfg(test)]
mod blast_command_tests;
#[cfg(test)]
mod has_files_under_tests;
#[cfg(test)]
mod refuse_blast_args_tests;
