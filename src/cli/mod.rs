//! CLI: the command line. One command, `serve` (`serve --mcp [--focus <dir>]... [-p <path>]`), the stdio MCP
//! server an agent launches for itself. Owned by the server lane.

mod parse_serve_args;
mod run;
mod serve_command;
mod serve_info_text;
mod serve_options;
mod serve_tty_text;

pub use parse_serve_args::parse_serve_args;
pub use run::run;
pub use serve_command::serve_command;
pub use serve_options::ServeOptions;

#[cfg(test)]
mod parse_serve_args_tests;
#[cfg(test)]
mod run_tests;
#[cfg(test)]
mod serve_command_tests;
#[cfg(test)]
mod serve_info_text_tests;
#[cfg(test)]
mod serve_options_tests;
#[cfg(test)]
mod serve_tty_text_tests;
