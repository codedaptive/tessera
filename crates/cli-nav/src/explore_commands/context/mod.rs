//! `context`: task context built from the tools lane's context pieces.

mod build_context_text;
mod context_command;
mod context_options;
pub use context_command::context_command;
#[cfg(test)]
mod build_context_text_tests;
#[cfg(test)]
mod context_command_tests;
#[cfg(test)]
mod context_options_tests;
