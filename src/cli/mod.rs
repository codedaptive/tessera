//! CLI: the command line. `serve` (`serve --mcp [--focus <dir>]... [-p <path>]`), the stdio MCP server an agent
//! launches for itself, and `worktree-hook`, the worktree PreToolUse hook. Owned by the server lane.

mod ascii_glyphs;
mod glyphs;
mod glyphs_for_terminal;
mod parse_serve_args;
mod run;
mod serve_command;
mod serve_info_text;
mod serve_options;
mod serve_tty_text;
mod supports_unicode;
mod unicode_glyphs;
mod worktree_hook_command;

pub use ascii_glyphs::ASCII_GLYPHS;
pub use glyphs::Glyphs;
pub use glyphs_for_terminal::glyphs_for_terminal;
pub use parse_serve_args::parse_serve_args;
pub use run::run;
pub use serve_command::serve_command;
pub use serve_options::ServeOptions;
pub use supports_unicode::supports_unicode;
pub use unicode_glyphs::UNICODE_GLYPHS;
pub use worktree_hook_command::worktree_hook_command;

#[cfg(test)]
mod ascii_glyphs_tests;
#[cfg(test)]
mod glyphs_for_terminal_tests;
#[cfg(test)]
mod glyphs_tests;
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
#[cfg(test)]
mod supports_unicode_tests;
#[cfg(test)]
mod unicode_glyphs_tests;
#[cfg(test)]
mod worktree_hook_command_tests;
