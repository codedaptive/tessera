//! `context`: task context built from the tools lane's context pieces.

mod build_context_text;
mod context_command;
pub use context_command::context_command;
#[cfg(test)]
mod build_context_text_tests;
#[cfg(test)]
mod context_command_tests;
