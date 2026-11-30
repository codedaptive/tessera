//! `<program> orphans`: the argument parser, `orphans_text`'s arguments and the answer's text behind
//! `orphans_command`.

mod orphans_command;
pub use orphans_command::orphans_command;
mod orphans_answer;
mod orphans_cli_args;
mod orphans_text_args;
mod parse_orphans_cli_args;
#[cfg(test)]
mod parse_orphans_cli_args_tests;
#[cfg(test)]
mod orphans_command_tests;
#[cfg(test)]
mod orphans_answer_tests;
#[cfg(test)]
mod orphans_cli_args_tests;
#[cfg(test)]
mod orphans_text_args_tests;
